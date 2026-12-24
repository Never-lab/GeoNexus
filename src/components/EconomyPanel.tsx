import React, { useState } from 'react';
import { AlertTriangle, Lock, TrendingUp, Package, Landmark, Percent } from 'lucide-react';
import { BudgetPolicy, GlobalMarket, Nation, PlayerRole, TaxPolicy } from '../engine/types';
import { LAFFER_PEAKS, lafferRate } from '../engine/simulation';
import {
  formatBillions,
  formatSignedBillions,
  RESOURCE_META,
  RESOURCE_ORDER,
} from '../engine/constants';

interface EconomyPanelProps {
  nation: Nation;
  market: GlobalMarket;
  playerRole: PlayerRole;
  onUpdateTaxes: (patch: Partial<TaxPolicy>) => void;
  onUpdateBudget: (patch: Partial<BudgetPolicy>) => void;
}

const TAX_SLIDERS: Array<{
  key: keyof TaxPolicy;
  label: string;
  min: number;
  max: number;
  hint: string;
}> = [
  { key: 'incomeTax', label: 'IRPEF / Redditi', min: 10, max: 55, hint: 'Colpisce Ceto Medio e Operai; principale fonte di gettito.' },
  { key: 'corporateTax', label: 'Imposte Imprese', min: 8, max: 45, hint: 'Impatta Imprenditori, investimenti e crescita del PIL.' },
  { key: 'vatTax', label: 'IVA / Consumi', min: 5, max: 30, hint: 'Aumenta subito i prezzi (inflazione) e pesa sulle famiglie.' },
  { key: 'energyExcise', label: 'Accise Energia', min: 0, max: 45, hint: 'Frena CO2 ma rincara bollette, trasporti e agricoltura.' },
  { key: 'tariffs', label: 'Dazi Doganali', min: 0, max: 40, hint: 'Protegge agricoltori e fabbriche locali ma aumenta inflazione.' },
  { key: 'wealthTax', label: 'Patrimoniale Grandi Capitali', min: 0, max: 15, hint: 'Gradita a Operai/Giovani, malvista dalla Finanza.' },
];

const BUDGET_SLIDERS: Array<{
  key: keyof BudgetPolicy;
  label: string;
  min: number;
  max: number;
  hint: string;
}> = [
  { key: 'healthcare', label: 'Sanità Pubblica', min: 2, max: 13, hint: 'Qualità ospedali, consenso Pensionati e Famiglie.' },
  { key: 'welfare', label: 'Pensioni & Welfare', min: 3, max: 19, hint: 'Rete sociale, consenso Pensionati e Operai.' },
  { key: 'education', label: 'Istruzione & Università', min: 1.5, max: 9, hint: 'Produttività futura, consenso Giovani.' },
  { key: 'infrastructure', label: 'Infrastrutture & Trasporti', min: 1, max: 9, hint: 'Moltiplicatore crescita PIL e logistica.' },
  { key: 'defense', label: 'Difesa & Sicurezza Nazionale', min: 0.5, max: 10, hint: 'Forza militare, impegni NATO e industria difesa.' },
  { key: 'researchGreen', label: 'Ricerca, Chip & Transizione Verde', min: 0.5, max: 7, hint: 'Spinta Alta Tecnologia, tagli CO2 e Ambientalisti.' },
  { key: 'security', label: 'Ordine Pubblico & Giustizia', min: 0.5, max: 5, hint: 'Riduce disordini e stabilizza le istituzioni.' },
];

const RESOURCE_INPUT_NAMES: Record<string, string> = Object.fromEntries(
  RESOURCE_ORDER.map((resId) => [
    resId,
    Object.keys(RESOURCE_META[resId].inputs)
      .map((k) => RESOURCE_META[k as keyof typeof RESOURCE_META].name)
      .join(', '),
  ])
);

const EconomyPanelInner: React.FC<EconomyPanelProps> = ({
  nation,
  market,
  playerRole,
  onUpdateTaxes,
  onUpdateBudget,
}) => {
  const [subTab, setSubTab] = useState<'taxes' | 'spend' | 'chains'>('taxes');
  const readOnly = playerRole !== 'government';

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
      {/* Fiscal Summary Header */}
      <div
        style={{
          display: 'grid',
          gridTemplateColumns: 'repeat(3, 1fr)',
          gap: 8,
          background: 'var(--bg-card, rgba(15, 24, 44, 0.82))',
          border: '1px solid var(--border-subtle, rgba(148,163,184,0.16))',
          borderRadius: 12,
          padding: '10px 12px',
        }}
      >
        <div>
          <div style={{ fontSize: 10, color: 'var(--text-muted)', fontWeight: 700, textTransform: 'uppercase' }}>Entrate / mese</div>
          <div className="num" style={{ fontSize: 15, fontWeight: 700, color: '#84c294' }}>
            +{formatBillions(nation.monthlyRevenueB)}
          </div>
        </div>
        <div>
          <div style={{ fontSize: 10, color: 'var(--text-muted)', fontWeight: 700, textTransform: 'uppercase' }}>Spese + Interessi</div>
          <div className="num" style={{ fontSize: 15, fontWeight: 700, color: '#e07b7b' }}>
            -{formatBillions(nation.monthlyExpenseB + nation.monthlyInterestB)}
          </div>
          <div className="num" style={{ fontSize: 10.5, color: 'var(--text-muted)' }}>
            di cui interessi {formatBillions(nation.monthlyInterestB)}
          </div>
        </div>
        <div>
          <div style={{ fontSize: 10, color: 'var(--text-muted)', fontWeight: 700, textTransform: 'uppercase' }}>Saldo Mensile</div>
          <div
            className="num"
            style={{
              fontSize: 15,
              fontWeight: 700,
              color: nation.monthlyBalanceB >= 0 ? '#84c294' : '#e07b7b',
            }}
          >
            {formatSignedBillions(nation.monthlyBalanceB)}
          </div>
          <div className="num" style={{ fontSize: 10.5, color: 'var(--text-secondary)' }}>
            Cassa: {formatBillions(nation.treasuryB)}
          </div>
        </div>
      </div>

      <div style={{ display: 'flex', gap: 6 }}>
        <button
          className={`btn ${subTab === 'taxes' ? 'btn-primary' : 'btn-ghost'}`}
          style={{ flex: 1, justifyContent: 'center' }}
          onClick={() => setSubTab('taxes')}
        >
          <Percent size={14} /> Tasse
        </button>
        <button
          className={`btn ${subTab === 'spend' ? 'btn-primary' : 'btn-ghost'}`}
          style={{ flex: 1, justifyContent: 'center' }}
          onClick={() => setSubTab('spend')}
        >
          <Landmark size={14} /> Spesa
        </button>
        <button
          className={`btn ${subTab === 'chains' ? 'btn-primary' : 'btn-ghost'}`}
          style={{ flex: 1, justifyContent: 'center' }}
          onClick={() => setSubTab('chains')}
        >
          <Package size={14} /> Filiere
        </button>
      </div>

      {readOnly && subTab !== 'chains' && (
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            gap: 8,
            padding: '9px 12px',
            borderRadius: 10,
            background: 'rgba(245, 158, 11, 0.14)',
            border: '1px solid rgba(245, 158, 11, 0.4)',
            color: '#fcd34d',
            fontSize: 12,
          }}
        >
          <Lock size={15} />
          Sei all’Opposizione: puoi monitorare i conti pubblici, ma solo il Governo può modificare tasse e spesa.
        </div>
      )}

      {subTab !== 'chains' && (
        <div
          style={{
            background: 'var(--bg-card, rgba(15, 24, 44, 0.82))',
            border: '1px solid var(--border-subtle, rgba(148,163,184,0.16))',
            borderRadius: 10,
            padding: '10px 12px',
            display: 'flex',
            justifyContent: 'space-between',
            alignItems: 'center',
          }}
        >
            <div>
              <div style={{ fontSize: 11, color: 'var(--text-secondary)' }}>Debito Pubblico / PIL</div>
              <div className="num" style={{ fontSize: 16, fontWeight: 700, color: nation.debtToGdpPct > 130 ? '#dec084' : '#ece7da' }}>
                {nation.debtToGdpPct.toFixed(1)}%
              </div>
            </div>
            <div>
              <div style={{ fontSize: 11, color: 'var(--text-secondary)' }}>Spread Titoli di Stato</div>
              <div className="num" style={{ fontSize: 16, fontWeight: 700, color: nation.spreadBps > 200 ? '#e07b7b' : '#9bc0db' }}>
                {Math.round(nation.spreadBps)} bps
              </div>
            </div>
            <div style={{ textAlign: 'right' }}>
              <div style={{ fontSize: 11, color: 'var(--text-secondary)' }}>Bilancia Comm./mese</div>
              <div className="num" style={{ fontSize: 15, fontWeight: 700, color: nation.tradeBalanceMonthlyB >= 0 ? '#84c294' : '#e07b7b' }}>
                {formatSignedBillions(nation.tradeBalanceMonthlyB)}
              </div>
            </div>
        </div>
      )}

      {subTab === 'taxes' && (
          <div
            style={{
              background: 'var(--bg-card, rgba(15, 24, 44, 0.82))',
              border: '1px solid var(--border-subtle, rgba(148,163,184,0.16))',
              borderRadius: 12,
              padding: '12px 14px',
            }}
          >
            <div style={{ display: 'flex', alignItems: 'center', gap: 6, marginBottom: 10, fontSize: 12, fontWeight: 700, textTransform: 'uppercase', color: '#e2e8f0' }}>
              <Percent size={14} color="#c8ae74" /> Aliquote Fiscali
            </div>
            <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
              {TAX_SLIDERS.map((s) => {
                const val = nation.taxes[s.key];
                const lafferPeak = LAFFER_PEAKS[s.key];
                const overLaffer = lafferPeak !== undefined && val > lafferPeak;
                const effective = lafferPeak !== undefined ? lafferRate(val, lafferPeak) : val;
                const efficiencyPct =
                  lafferPeak !== undefined && val > 0
                    ? Math.round((effective / val) * 100)
                    : 100;
                const peakPct =
                  lafferPeak !== undefined
                    ? Math.max(0, Math.min(100, ((lafferPeak - s.min) / (s.max - s.min)) * 100))
                    : null;

                return (
                  <div
                    key={s.key}
                    style={
                      overLaffer
                        ? {
                            background: 'rgba(194, 93, 93, 0.08)',
                            border: '1px solid rgba(194, 93, 93, 0.34)',
                            borderRadius: 7,
                            padding: '7px 9px',
                          }
                        : undefined
                    }
                  >
                    <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 6, fontSize: 12.5 }}>
                      <div style={{ display: 'flex', alignItems: 'center', gap: 6, flexWrap: 'wrap' }}>
                        <span style={{ color: '#ece7da', fontWeight: 600 }}>{s.label}</span>
                        {lafferPeak !== undefined && (
                          <span
                            className="num"
                            style={{
                              fontSize: 9.5,
                              fontWeight: 700,
                              padding: '1px 5px',
                              borderRadius: 4,
                              background: overLaffer
                                ? 'rgba(194, 93, 93, 0.22)'
                                : 'rgba(154, 165, 177, 0.14)',
                              border: overLaffer
                                ? '1px solid rgba(194, 93, 93, 0.5)'
                                : '1px solid rgba(154, 165, 177, 0.22)',
                              color: overLaffer ? '#f0a6a6' : '#9ea8b3',
                            }}
                            title={
                              overLaffer
                                ? `Aliquota oltre la soglia Laffer (${lafferPeak}%): resa fiscale effettiva ${effective.toFixed(1)}% (${efficiencyPct}%)`
                                : `Soglia curva di Laffer: oltre il ${lafferPeak}% crescono evasione ed erosione della base imponibile`
                            }
                          >
                            {overLaffer ? `Oltre Laffer (${lafferPeak}%)` : `Picco Laffer ${lafferPeak}%`}
                          </span>
                        )}
                      </div>
                      <span
                        className="num"
                        style={{
                          color: overLaffer ? '#e69494' : '#e5d4a6',
                          fontWeight: 700,
                          whiteSpace: 'nowrap',
                        }}
                      >
                        {val.toFixed(1)}%
                      </span>
                    </div>
                    <input
                      type="range"
                      className="geo-slider"
                      min={s.min}
                      max={s.max}
                      step={0.5}
                      disabled={readOnly}
                      value={val}
                      onChange={(e) => onUpdateTaxes({ [s.key]: parseFloat(e.target.value) })}
                    />
                    {peakPct !== null && (
                      <div
                        style={{
                          position: 'relative',
                          height: 4,
                          borderRadius: 2,
                          marginTop: 2,
                          background: `linear-gradient(90deg, rgba(110,168,125,0.34) 0%, rgba(110,168,125,0.34) ${peakPct}%, rgba(194,93,93,0.45) ${peakPct}%, rgba(194,93,93,0.58) 100%)`,
                        }}
                        title={`Zona ottimale fino al ${lafferPeak}% · Rendimenti decrescenti oltre ${lafferPeak}%`}
                      >
                        <span
                          style={{
                            position: 'absolute',
                            left: `${peakPct}%`,
                            top: -2,
                            width: 2,
                            height: 8,
                            background: '#e5d4a6',
                            transform: 'translateX(-50%)',
                          }}
                        />
                      </div>
                    )}
                    {overLaffer ? (
                      <div
                        style={{
                          display: 'flex',
                          alignItems: 'center',
                          gap: 5,
                          fontSize: 11,
                          color: '#eb9b9b',
                          marginTop: 4,
                          lineHeight: 1.35,
                        }}
                      >
                        <AlertTriangle size={12} style={{ flexShrink: 0 }} />
                        <span>
                          Rendimento decrescente: gettito effettivo{' '}
                          <strong className="num">{effective.toFixed(1)}%</strong> ({efficiencyPct}% resa) — evasione in aumento.
                        </span>
                      </div>
                    ) : (
                      <div style={{ fontSize: 11.5, color: 'var(--text-muted)', marginTop: 3 }}>{s.hint}</div>
                    )}
                  </div>
                );
              })}
            </div>
          </div>
      )}

      {subTab === 'spend' && (
          <div
            style={{
              background: 'var(--bg-card, rgba(15, 24, 44, 0.82))',
              border: '1px solid var(--border-subtle, rgba(148,163,184,0.16))',
              borderRadius: 12,
              padding: '12px 14px',
            }}
          >
            <div style={{ display: 'flex', alignItems: 'center', gap: 6, marginBottom: 10, fontSize: 12, fontWeight: 700, textTransform: 'uppercase', color: '#ece7da' }}>
              <TrendingUp size={14} color="#84c294" /> Spesa Pubblica (% del PIL)
            </div>
            <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
              {BUDGET_SLIDERS.map((s) => {
                const val = nation.budget[s.key];
                const monthlyCost = (nation.gdpB * (val / 100)) / 12;
                return (
                  <div key={s.key}>
                    <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 12.5 }}>
                      <span style={{ color: '#ece7da', fontWeight: 600 }}>{s.label}</span>
                      <span className="num" style={{ color: '#84c294', fontWeight: 700 }}>
                        {val.toFixed(1)}% <span style={{ color: 'var(--text-muted)', fontWeight: 500 }}>({formatBillions(monthlyCost)}/m)</span>
                      </span>
                    </div>
                    <input
                      type="range"
                      className="geo-slider"
                      min={s.min}
                      max={s.max}
                      step={0.5}
                      disabled={readOnly}
                      value={val}
                      onChange={(e) => onUpdateBudget({ [s.key]: parseFloat(e.target.value) })}
                    />
                    <div style={{ fontSize: 11.5, color: 'var(--text-muted)', marginTop: 2 }}>{s.hint}</div>
                  </div>
                );
              })}
            </div>
          </div>
      )}

      {subTab === 'chains' && (
        /* Supply Chains & 8 Real Goods */
        <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
          <div style={{ fontSize: 12, color: '#94a3b8', padding: '0 2px' }}>
            Le filiere sono interconnesse: la carenza di <strong style={{ color: '#fbbf24' }}>Energia</strong> o{' '}
            <strong style={{ color: '#f97316' }}>Gas & Petrolio</strong> riduce la produzione di Manifattura, Chip e Servizi e fa salire i prezzi.
          </div>
          {RESOURCE_ORDER.map((resId) => {
            const meta = RESOURCE_META[resId];
            const bal = nation.resources[resId];
            const globalPrice = market.prices[resId] ?? 100;
            const ratio = bal.demand > 0 ? bal.production / bal.demand : 1;
            const inputNames = RESOURCE_INPUT_NAMES[resId] ?? '';
            return (
              <div
                key={resId}
                className="perf-list-card"
                style={{
                  background: 'var(--bg-card, rgba(15, 24, 44, 0.82))',
                  border:
                    bal.shortagePct > 8
                      ? '1px solid rgba(244, 63, 94, 0.45)'
                      : '1px solid var(--border-subtle, rgba(148,163,184,0.16))',
                  borderRadius: 10,
                  padding: '10px 12px',
                }}
              >
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
                  <div style={{ display: 'flex', alignItems: 'center', gap: 7 }}>
                    <span style={{ width: 9, height: 9, borderRadius: 3, background: meta.color }} />
                    <span style={{ fontSize: 13, fontWeight: 600, color: '#f1f5f9' }}>{meta.name}</span>
                  </div>
                  <div style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
                    {bal.shortagePct > 5 ? (
                      <span
                        className="num"
                        style={{
                          fontSize: 10,
                          fontWeight: 700,
                          padding: '2px 6px',
                          borderRadius: 6,
                          background: 'rgba(244,63,94,0.2)',
                          color: '#fda4af',
                        }}
                      >
                        CARENZA -{bal.shortagePct.toFixed(0)}%
                      </span>
                    ) : bal.netExport > 0 ? (
                      <span
                        className="num"
                        style={{
                          fontSize: 10,
                          fontWeight: 700,
                          padding: '2px 6px',
                          borderRadius: 6,
                          background: 'rgba(16,185,129,0.18)',
                          color: '#6ee7b7',
                        }}
                      >
                        EXPORT +{bal.netExport.toFixed(0)}
                      </span>
                    ) : (
                      <span
                        className="num"
                        style={{
                          fontSize: 10,
                          fontWeight: 700,
                          padding: '2px 6px',
                          borderRadius: 5,
                          background: 'rgba(125, 156, 181, 0.18)',
                          color: '#bed2e3',
                        }}
                      >
                        IMPORT {bal.netExport.toFixed(0)}
                      </span>
                    )}
                    <span className="num" style={{ fontSize: 11, color: bal.localPriceIdx > 115 ? '#e07b7b' : '#cbd5e1' }}>
                      Prezzo {Math.round(bal.localPriceIdx)}
                    </span>
                  </div>
                </div>

                <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 11, color: 'var(--text-secondary)', marginTop: 5 }}>
                  <span className="num">
                    Prod: <strong style={{ color: '#ece7da' }}>{bal.production.toFixed(0)}</strong> / Dom:{' '}
                    <strong style={{ color: '#ece7da' }}>{bal.demand.toFixed(0)}</strong> {meta.unit}
                  </span>
                  <span className="num">Mercato globale: {Math.round(globalPrice)}</span>
                </div>

                <div style={{ height: 5, borderRadius: 99, background: 'rgba(148,163,184,0.16)', overflow: 'hidden', marginTop: 5 }}>
                  <div
                    style={{
                      width: `${Math.min(100, Math.max(4, ratio * 80))}%`,
                      height: '100%',
                      background: bal.shortagePct > 8 ? '#c25d5d' : meta.color,
                    }}
                  />
                </div>

                <div style={{ fontSize: 11.5, color: 'var(--text-muted)', marginTop: 4 }}>
                  {inputNames ? `Richiede: ${inputNames} · ` : ''}
                  {meta.description}
                </div>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
};

export const EconomyPanel = React.memo(EconomyPanelInner);
