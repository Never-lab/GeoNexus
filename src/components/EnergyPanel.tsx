import React, { useMemo } from 'react';
import { Flame, Hammer, Lock, Trash2, Wind, Zap } from 'lucide-react';
import { Nation, PlantType, PlayerRole } from '../engine/types';
import { formatBillions, PLANT_BLUEPRINTS } from '../engine/constants';

interface EnergyPanelProps {
  nation: Nation;
  playerRole: PlayerRole;
  onBuildPlant: (type: PlantType) => void;
  onDecommissionPlant: (plantId: string) => void;
}

const PLANT_TYPES: PlantType[] = ['nuclear', 'solar', 'wind', 'hydro', 'gas', 'coal'];

const EnergyPanelInner: React.FC<EnergyPanelProps> = ({
  nation,
  playerRole,
  onBuildPlant,
  onDecommissionPlant,
}) => {
  const readOnly = playerRole !== 'government';
  const ratioPct = Math.round(nation.energyReserveRatio * 100);
  const deficitGW = nation.energySupplyGW - nation.energyDemandGW;
  const nuclearLocked = nation.isoNum === '380' && !nation.activeLawIds.includes('nuclear_revival');

  const { operationalPlants, buildingPlants } = useMemo(() => {
    const operational: typeof nation.powerPlants = [];
    const building: typeof nation.powerPlants = [];
    for (let i = 0; i < nation.powerPlants.length; i++) {
      const p = nation.powerPlants[i];
      if (p.buildDaysLeft <= 0) {
        operational.push(p);
      } else {
        building.push(p);
      }
    }
    return { operationalPlants: operational, buildingPlants: building };
  }, [nation.powerPlants]);

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
      {/* Live Electric Grid Banner */}
      <div
        style={{
          background:
            ratioPct < 96
              ? 'linear-gradient(135deg, rgba(244, 63, 94, 0.18), rgba(15, 24, 44, 0.92))'
              : 'linear-gradient(135deg, rgba(16, 185, 129, 0.14), rgba(15, 24, 44, 0.92))',
          border:
            ratioPct < 96
              ? '1px solid rgba(244, 63, 94, 0.45)'
              : '1px solid rgba(16, 185, 129, 0.35)',
          borderRadius: 12,
          padding: '12px 14px',
        }}
      >
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: 7 }}>
            <Zap size={18} color="#c99d50" />
            <div>
              <div style={{ fontSize: 13, fontWeight: 700, color: '#ece7da' }}>
                Rete Elettrica Nazionale
              </div>
              <div style={{ fontSize: 11.5, color: 'var(--text-secondary)' }}>
                {deficitGW >= 0
                  ? `Margine di riserva sicuro (+${deficitGW.toFixed(1)} GW)`
                  : `ATTENZIONE: Deficit di ${Math.abs(deficitGW).toFixed(1)} GW — le industrie stanno rallentando!`}
              </div>
            </div>
          </div>
          <div style={{ textAlign: 'right' }}>
            <div
              className="num"
              style={{
                fontSize: 20,
                fontWeight: 800,
                color: ratioPct < 96 ? '#e07b7b' : ratioPct < 104 ? '#dec084' : '#84c294',
              }}
            >
              {ratioPct}%
            </div>
            <div style={{ fontSize: 10, color: 'var(--text-muted)', fontWeight: 700 }}>COPERTURA</div>
          </div>
        </div>

        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(3, 1fr)', gap: 8, marginTop: 10 }}>
          <div style={{ background: 'rgba(14, 18, 23, 0.72)', borderRadius: 7, padding: '7px 9px' }}>
            <div style={{ fontSize: 10.5, color: 'var(--text-muted)' }}>Produzione</div>
            <div className="num" style={{ fontSize: 14, fontWeight: 700, color: '#84c294' }}>
              {nation.energySupplyGW.toFixed(1)} GW
            </div>
          </div>
          <div style={{ background: 'rgba(14, 18, 23, 0.72)', borderRadius: 7, padding: '7px 9px' }}>
            <div style={{ fontSize: 10.5, color: 'var(--text-muted)' }}>Domanda Rete</div>
            <div className="num" style={{ fontSize: 14, fontWeight: 700, color: '#dec084' }}>
              {nation.energyDemandGW.toFixed(1)} GW
            </div>
          </div>
          <div style={{ background: 'rgba(14, 18, 23, 0.72)', borderRadius: 7, padding: '7px 9px' }}>
            <div style={{ fontSize: 10.5, color: 'var(--text-muted)' }}>Emissioni CO2</div>
            <div className="num" style={{ fontSize: 14, fontWeight: 700, color: '#ece7da' }}>
              {Math.round(nation.co2EmissionsMt)} Mt
            </div>
          </div>
        </div>
      </div>

      {/* Build New Power Plants */}
      <div
        style={{
          background: 'var(--bg-card, rgba(15, 24, 44, 0.82))',
          border: '1px solid var(--border-subtle, rgba(148,163,184,0.16))',
          borderRadius: 12,
          padding: '12px 14px',
        }}
      >
        <div style={{ display: 'flex', alignItems: 'center', gap: 6, marginBottom: 10, fontSize: 12, fontWeight: 700, textTransform: 'uppercase', color: '#ece7da' }}>
          <Hammer size={14} color="#c8ae74" /> Costruisci Nuove Centrali (Visibili su Mappa e Globo)
        </div>
        <div style={{ display: 'grid', gridTemplateColumns: '1fr', gap: 8 }}>
          {PLANT_TYPES.map((type) => {
            const bp = PLANT_BLUEPRINTS[type];
            const isLocked = type === 'nuclear' && nuclearLocked;
            return (
              <div
                key={type}
                style={{
                  background: 'rgba(5, 9, 20, 0.55)',
                  border: `1px solid ${isLocked ? 'rgba(245, 158, 11, 0.35)' : 'rgba(148, 163, 184, 0.16)'}`,
                  borderRadius: 10,
                  padding: '9px 11px',
                  display: 'flex',
                  justifyContent: 'space-between',
                  alignItems: 'center',
                  gap: 10,
                }}
              >
                <div style={{ flex: 1 }}>
                  <div style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
                    <span style={{ width: 9, height: 9, borderRadius: '50%', background: bp.color }} />
                    <span style={{ fontSize: 12.5, fontWeight: 700, color: '#f1f5f9' }}>{bp.name}</span>
                  </div>
                  <div className="num" style={{ display: 'flex', flexWrap: 'wrap', gap: 10, fontSize: 11, color: 'var(--text-secondary)', marginTop: 5 }}>
                    <span style={{ color: '#84c294', fontWeight: 700 }}>+{bp.capacityGW.toFixed(1)} GW</span>
                    <span>Costo: {formatBillions(bp.costB)}</span>
                    <span>Cantiere: {bp.buildDays}g</span>
                    <span>CO2: {bp.co2PerGW}/GW</span>
                  </div>
                  {isLocked && (
                    <div style={{ fontSize: 11, color: '#dec084', marginTop: 4, display: 'flex', alignItems: 'center', gap: 4 }}>
                      <Lock size={11} /> Approva prima il “Piano Nucleare SMR” in Parlamento!
                    </div>
                  )}
                </div>
                <button
                  className="btn btn-primary"
                  disabled={readOnly || isLocked}
                  onClick={() => onBuildPlant(type)}
                  style={{ whiteSpace: 'nowrap', opacity: readOnly || isLocked ? 0.45 : 1 }}
                >
                  Costruisci
                </button>
              </div>
            );
          })}
        </div>
      </div>

      {/* Under Construction */}
      {buildingPlants.length > 0 && (
        <div
          style={{
            background: 'var(--bg-card, rgba(15, 24, 44, 0.82))',
            border: '1px solid rgba(251, 191, 36, 0.32)',
            borderRadius: 12,
            padding: '12px 14px',
          }}
        >
          <div style={{ fontSize: 12, fontWeight: 700, textTransform: 'uppercase', color: '#fbbf24', marginBottom: 8 }}>
            Cantieri Energetici Attivi ({buildingPlants.length})
          </div>
          <div style={{ display: 'flex', flexDirection: 'column', gap: 7 }}>
            {buildingPlants.map((p) => {
              const bp = PLANT_BLUEPRINTS[p.type];
              const pct = Math.round(((p.totalBuildDays - p.buildDaysLeft) / Math.max(1, p.totalBuildDays)) * 100);
              return (
                <div key={p.id} style={{ background: 'rgba(5,9,20,0.45)', borderRadius: 8, padding: '8px 10px' }}>
                  <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 12 }}>
                    <span style={{ color: '#f1f5f9', fontWeight: 600 }}>{p.name}</span>
                    <span className="num" style={{ color: '#fbbf24' }}>
                      -{p.buildDaysLeft} giorni ({pct}%)
                    </span>
                  </div>
                  <div style={{ height: 4, borderRadius: 99, background: 'rgba(148,163,184,0.18)', marginTop: 5, overflow: 'hidden' }}>
                    <div style={{ width: `${pct}%`, height: '100%', background: bp.color }} />
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      )}

      {/* Operational Power Plants */}
      <div
        style={{
          background: 'var(--bg-card, rgba(15, 24, 44, 0.82))',
          border: '1px solid var(--border-subtle, rgba(148,163,184,0.16))',
          borderRadius: 12,
          padding: '12px 14px',
        }}
      >
        <div style={{ display: 'flex', alignItems: 'center', gap: 6, marginBottom: 8, fontSize: 12, fontWeight: 700, textTransform: 'uppercase', color: '#e2e8f0' }}>
          <Wind size={14} color="#34d399" /> Impianti Operativi ({operationalPlants.length})
        </div>
        <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
          {operationalPlants.map((p) => {
            const bp = PLANT_BLUEPRINTS[p.type];
            return (
              <div
                key={p.id}
                className="perf-list-card"
                style={{
                  display: 'flex',
                  justifyContent: 'space-between',
                  alignItems: 'center',
                  padding: '7px 10px',
                  borderRadius: 8,
                  background: 'rgba(5, 9, 20, 0.45)',
                  border: '1px solid rgba(148, 163, 184, 0.12)',
                }}
              >
                <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                  <span style={{ width: 8, height: 8, borderRadius: '50%', background: bp.color }} />
                  <div>
                    <div style={{ fontSize: 12, fontWeight: 600, color: '#e2e8f0' }}>{p.name}</div>
                    <div className="num" style={{ fontSize: 10.5, color: '#94a3b8' }}>
                      {p.capacityGW.toFixed(1)} GW · Manut. {formatBillions(p.maintenanceMonthlyB)}/m
                      {p.co2PerGW > 1 && (
                        <span style={{ color: '#fb923c', marginLeft: 6 }}>
                          <Flame size={10} style={{ display: 'inline', verticalAlign: 'middle' }} /> Fossile
                        </span>
                      )}
                    </div>
                  </div>
                </div>
                {!readOnly && operationalPlants.length > 1 && (
                  <button
                    className="btn btn-ghost"
                    title="Dismetti impianto"
                    style={{ padding: '4px 7px', color: '#fb7185' }}
                    onClick={() => onDecommissionPlant(p.id)}
                  >
                    <Trash2 size={13} />
                  </button>
                )}
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
};

export const EnergyPanel = React.memo(EnergyPanelInner);
