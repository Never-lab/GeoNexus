import React, { useMemo, useState } from 'react';
import {
  Flame,
  Handshake,
  Search,
  ShieldAlert,
  Sparkles,
  Zap,
} from 'lucide-react';
import { Nation, WorldState } from '../engine/types';
import { formatBillions } from '../engine/constants';
import { BLOC_LABEL, RESEARCH_NODES } from '../engine/systems';
import { FlagBadge } from './FlagBadge';

interface DiplomacyPanelProps {
  world: WorldState;
  player: Nation;
  onInspectNation: (isoNum: string) => void;
  onDiplomaticAction: (
    targetIso: string,
    action: 'improve' | 'trade_deal' | 'energy_deal'
  ) => void;
}

export const DiplomacyPanel: React.FC<DiplomacyPanelProps> = ({
  world,
  player,
  onInspectNation,
  onDiplomaticAction,
}) => {
  const canGovAct = world.playerRole === 'government';
  const [query, setQuery] = useState('');
  const [filter, setFilter] = useState<'major' | 'all' | 'allies' | 'rivals'>('major');

  const isEU = player.alliances.includes('UE');

  const otherNations = useMemo(() => {
    const q = query.trim().toLowerCase();
    return Object.values(world.nations)
      .filter((n) => n.isoNum !== player.isoNum)
      .filter((n) => {
        if (q && !n.name.toLowerCase().includes(q) && !n.continent.toLowerCase().includes(q)) {
          return false;
        }
        const rel = player.relations[n.isoNum] ?? 0;
        if (filter === 'major') return n.isMajor;
        if (filter === 'allies')
          return (
            rel >= 40 ||
            player.tradePartners.includes(n.isoNum) ||
            n.alliances.some((a) => player.alliances.includes(a))
          );
        if (filter === 'rivals')
          return rel < -15 || player.atWarWith.includes(n.isoNum) || player.sanctionsAgainst.includes(n.isoNum);
        return true;
      })
      .sort((a, b) => b.gdpB - a.gdpB);
  }, [world.nations, player, query, filter]);

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
      {/* EU Federation Milestone Card (if player is in UE) */}
      {isEU && (
        <div
          style={{
            background: 'linear-gradient(135deg, rgba(37, 99, 235, 0.24), rgba(15, 24, 44, 0.92))',
            border: '1px solid rgba(96, 165, 250, 0.45)',
            borderRadius: 12,
            padding: '11px 13px',
          }}
        >
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: 7, fontSize: 12.5, fontWeight: 700, color: '#93c5fd' }}>
              <Sparkles size={15} color="#fde047" />
              {world.euFederated ? 'Federazione Europea Proclamata!' : 'Progetto Federazione Europea'}
            </div>
            <span className="num" style={{ fontSize: 13, fontWeight: 800, color: '#fde047' }}>
              {Math.round(world.euFederationProgress)}%
            </span>
          </div>
          <div style={{ height: 6, borderRadius: 99, background: 'rgba(15, 23, 42, 0.7)', marginTop: 7, overflow: 'hidden' }}>
            <div
              style={{
                width: `${Math.min(100, world.euFederationProgress)}%`,
                height: '100%',
                background: 'linear-gradient(90deg, #3b82f6, #fde047)',
              }}
            />
          </div>
          <div style={{ fontSize: 11, color: '#cbd5e1', marginTop: 6 }}>
            {world.euFederated
              ? 'Mercato unico integrato, difesa comune e debito federale attivo: spread ridotto e crescita PIL potenziata!'
              : 'Approva i trattati UE in Parlamento o fai pressione diplomatica sui partner UE per raggiungere il 100%.'}
          </div>
        </div>
      )}

      {/* Active Wars Global Monitor */}
      {world.activeWars.length > 0 && (
        <div
          style={{
            background: 'rgba(244, 63, 94, 0.12)',
            border: '1px solid rgba(244, 63, 94, 0.35)',
            borderRadius: 10,
            padding: '9px 12px',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: 6, fontSize: 11.5, fontWeight: 700, color: '#fda4af', marginBottom: 5 }}>
            <Flame size={13} /> Conflitti Attivi nel Mondo ({world.activeWars.length})
          </div>
          {world.activeWars.map((w) => {
            const att = world.nations[w.attackerIso];
            const def = world.nations[w.defenderIso];
            if (!att || !def) return null;
            return (
              <div
                key={w.id}
                style={{
                  display: 'flex',
                  justifyContent: 'space-between',
                  alignItems: 'center',
                  fontSize: 11.5,
                  color: '#fecdd3',
                  padding: '3px 0',
                }}
              >
                <span>
                  {att.flag} {att.name} vs {def.flag} {def.name}
                </span>
                <span className="num" style={{ fontSize: 10.5, color: '#fda4af' }}>
                  Fronte {w.attackerProgress > 0 ? '+' : ''}{Math.round(w.attackerProgress)} · {Math.round(w.intensity)}%
                </span>
              </div>
            );
          })}
        </div>
      )}

      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(2, 1fr)', gap: 7 }}>
        <div style={{ background: 'var(--bg-card)', border: '1px solid var(--border-subtle)', borderRadius: 9, padding: '8px 10px' }}>
          <div style={{ fontSize: 10, color: '#94a3b8' }}>BLOCCO</div>
          <div style={{ fontSize: 13, fontWeight: 700, color: '#e0dcd0' }}>
            {player.bloc ? BLOC_LABEL[player.bloc] : 'In revisione'}
          </div>
        </div>
        <div style={{ background: 'var(--bg-card)', border: '1px solid var(--border-subtle)', borderRadius: 9, padding: '8px 10px' }}>
          <div style={{ fontSize: 10, color: '#94a3b8' }}>RICERCA</div>
          <div style={{ fontSize: 11, color: '#cbd5e1', marginTop: 3, lineHeight: 1.45 }}>
            {RESEARCH_NODES.map((node) => {
              const done = player.researchCompleted?.includes(node.id);
              const progress = player.researchProgress?.[node.id] ?? 0;
              return (
                <div key={node.id}>
                  {node.label}: {done ? 'completata' : `${Math.round(progress)}/${node.threshold}`}
                </div>
              );
            })}
          </div>
        </div>
      </div>

      {/* Active Partnerships Summary */}
      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(3, 1fr)', gap: 7 }}>
        <div style={{ background: 'var(--bg-card)', border: '1px solid var(--border-subtle)', borderRadius: 9, padding: '8px 10px' }}>
          <div style={{ fontSize: 10, color: '#94a3b8' }}>ACCORDI COMM.</div>
          <div className="num" style={{ fontSize: 16, fontWeight: 700, color: '#38bdf8' }}>
            {player.tradePartners.length}
          </div>
        </div>
        <div style={{ background: 'var(--bg-card)', border: '1px solid var(--border-subtle)', borderRadius: 9, padding: '8px 10px' }}>
          <div style={{ fontSize: 10, color: '#94a3b8' }}>PARTNER ENERGIA</div>
          <div className="num" style={{ fontSize: 16, fontWeight: 700, color: '#fbbf24' }}>
            {player.energyPartners.length}
          </div>
        </div>
        <div style={{ background: 'var(--bg-card)', border: '1px solid var(--border-subtle)', borderRadius: 9, padding: '8px 10px' }}>
          <div style={{ fontSize: 10, color: '#94a3b8' }}>SANZIONI ATTIVE</div>
          <div className="num" style={{ fontSize: 16, fontWeight: 700, color: '#fb7185' }}>
            {player.sanctionsAgainst.length}
          </div>
        </div>
      </div>

      {/* Search & Filter */}
      <div style={{ display: 'flex', flexDirection: 'column', gap: 7 }}>
        <div style={{ position: 'relative' }}>
          <Search
            size={14}
            color="#64748b"
            style={{ position: 'absolute', left: 10, top: '50%', transform: 'translateY(-50%)' }}
          />
          <input
            type="text"
            placeholder="Cerca una nazione (es. Germania, USA, Cina, Ucraina)..."
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            style={{
              width: '100%',
              boxSizing: 'border-box',
              padding: '8px 10px 8px 32px',
              borderRadius: 9,
              background: 'rgba(5, 9, 20, 0.72)',
              border: '1px solid var(--border-subtle)',
              color: '#f1f5f9',
              fontSize: 12.5,
              outline: 'none',
            }}
          />
        </div>
        <div style={{ display: 'flex', gap: 5 }}>
          {[
            { id: 'major', label: 'Potenze (45+)' },
            { id: 'allies', label: 'Partner & Alleati' },
            { id: 'rivals', label: 'Tensioni' },
            { id: 'all', label: 'Tutte (~175)' },
          ].map((f) => (
            <button
              key={f.id}
              className={`btn ${filter === f.id ? 'btn-primary' : 'btn-ghost'}`}
              style={{ flex: 1, justifyContent: 'center', fontSize: 11, padding: '5px 6px' }}
              onClick={() => setFilter(f.id as typeof filter)}
            >
              {f.label}
            </button>
          ))}
        </div>
      </div>

      {/* Nations List */}
      <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
        {otherNations.slice(0, 60).map((n) => {
          const rel = Math.round(player.relations[n.isoNum] ?? 0);
          const hasTrade = player.tradePartners.includes(n.isoNum);
          const hasEnergy = player.energyPartners.includes(n.isoNum);
          const isSanctioned = player.sanctionsAgainst.includes(n.isoNum);
          const atWar = player.atWarWith.includes(n.isoNum);
          const relColor =
            atWar ? '#f43f5e' : rel >= 40 ? '#10b981' : rel >= 0 ? '#94a3b8' : '#fb7185';

          return (
            <div
              key={n.isoNum}
              style={{
                background: 'rgba(5, 9, 20, 0.52)',
                border: atWar
                  ? '1px solid rgba(244, 63, 94, 0.5)'
                  : '1px solid rgba(148, 163, 184, 0.14)',
                borderRadius: 10,
                padding: '9px 11px',
                display: 'flex',
                flexDirection: 'column',
                gap: 6,
              }}
            >
              <button
                type="button"
                onClick={() => onInspectNation(n.isoNum)}
                style={{
                  display: 'flex',
                  justifyContent: 'space-between',
                  alignItems: 'center',
                  width: '100%',
                  textAlign: 'left',
                  cursor: 'pointer',
                }}
              >
                <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                  <FlagBadge iso2={n.iso2} size={18} />
                  <div>
                    <div style={{ fontSize: 13, fontWeight: 600, color: '#f1f5f9' }}>{n.name}</div>
                    <div className="num" style={{ fontSize: 10.5, color: '#94a3b8' }}>
                      PIL {formatBillions(n.gdpB)} · {n.bloc ? BLOC_LABEL[n.bloc] : n.alliances.join(', ') || n.continent}
                    </div>
                  </div>
                </div>
                <div style={{ textAlign: 'right' }}>
                  <div className="num" style={{ fontSize: 13, fontWeight: 700, color: relColor }}>
                    {atWar ? 'IN GUERRA' : `${rel >= 0 ? '+' : ''}${rel}`}
                  </div>
                  <div style={{ display: 'flex', gap: 4, justifyContent: 'flex-end', marginTop: 2 }}>
                    {hasTrade && <Handshake size={12} color="#38bdf8" />}
                    {hasEnergy && <Zap size={12} color="#fbbf24" />}
                    {isSanctioned && <ShieldAlert size={12} color="#fb7185" />}
                  </div>
                </div>
              </button>
              {canGovAct && !atWar && (
                <div style={{ display: 'flex', flexWrap: 'wrap', gap: 5 }}>
                  <button
                    className="btn btn-ghost"
                    style={{ fontSize: 10.5, padding: '3px 7px' }}
                    onClick={() => onDiplomaticAction(n.isoNum, 'improve')}
                  >
                    Dialogo
                  </button>
                  {!hasTrade && (
                    <button
                      className="btn btn-ghost"
                      style={{ fontSize: 10.5, padding: '3px 7px' }}
                      onClick={() => onDiplomaticAction(n.isoNum, 'trade_deal')}
                    >
                      Accordo
                    </button>
                  )}
                  {!hasEnergy && (
                    <button
                      className="btn btn-ghost"
                      style={{ fontSize: 10.5, padding: '3px 7px' }}
                      onClick={() => onDiplomaticAction(n.isoNum, 'energy_deal')}
                    >
                      Energia
                    </button>
                  )}
                </div>
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
};
