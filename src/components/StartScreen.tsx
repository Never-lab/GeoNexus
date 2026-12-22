import React, { useMemo, useState } from 'react';
import { FolderOpen, Globe2, Play, Search, Shield, Users } from 'lucide-react';
import { Nation, PlayerRole, SaveMeta } from '../engine/types';
import { formatBillions } from '../engine/constants';
import { getHeadOfGovernment } from '../data/politicians';
import { FlagBadge } from './FlagBadge';
import { PoliticianPortrait } from './PoliticianPortrait';

interface StartScreenProps {
  nations: Record<string, Nation>;
  featuredIsos: string[];
  selectedIso: string;
  selectedRole: PlayerRole;
  saves: SaveMeta[];
  onSelectNation: (isoNum: string) => void;
  onSelectRole: (role: PlayerRole) => void;
  onStartGame: () => void;
  onOpenLoadModal: () => void;
}

export const StartScreen: React.FC<StartScreenProps> = ({
  nations,
  featuredIsos,
  selectedIso,
  selectedRole,
  saves,
  onSelectNation,
  onSelectRole,
  onStartGame,
  onOpenLoadModal,
}) => {
  const [search, setSearch] = useState('');
  const current = nations[selectedIso] ?? Object.values(nations)[0];
  const currentLeader = current ? getHeadOfGovernment(current) : null;

  const displayedNations = useMemo(() => {
    const q = search.trim().toLowerCase();
    if (!q) {
      return featuredIsos.map((iso) => nations[iso]).filter(Boolean);
    }
    return Object.values(nations)
      .filter((n) => n.name.toLowerCase().includes(q) || n.continent.toLowerCase().includes(q))
      .sort((a, b) => b.gdpB - a.gdpB)
      .slice(0, 18);
  }, [nations, featuredIsos, search]);

  return (
    <div
      style={{
        position: 'fixed',
        top: 0,
        left: 0,
        bottom: 0,
        width: 470,
        maxWidth: '94vw',
        background:
          'linear-gradient(90deg, rgba(14, 18, 22, 0.96) 0%, rgba(18, 22, 27, 0.90) 86%, rgba(18, 22, 27, 0.0) 100%)',
        padding: '18px 26px 18px 22px',
        display: 'flex',
        flexDirection: 'column',
        gap: 10,
        zIndex: 25,
        overflowY: 'auto',
        overflowX: 'hidden',
      }}
    >
      {/* Logo & Title */}
      <div>
        <div style={{ display: 'inline-flex', alignItems: 'center', gap: 7, fontSize: 11, fontWeight: 700, letterSpacing: '0.14em', textTransform: 'uppercase', color: '#c8ae74' }}>
          <Globe2 size={14} /> Simulatore Geopolitico Globale · 1 Gennaio 2026
        </div>
        <h1 style={{ margin: '3px 0 3px', fontSize: 28, fontWeight: 800, letterSpacing: '0.02em', fontFamily: 'Georgia, "Palatino Linotype", serif', color: '#ece7da' }}>
          GeoNexus <span style={{ color: '#c8ae74' }}>2026</span>
        </h1>
        <p style={{ margin: 0, fontSize: 12.5, color: '#9aa4ae', lineHeight: 1.45 }}>
          Clicca qualsiasi nazione sulla mappa strategica oppure sceglila qui sotto. Gestisci rete elettrica, filiere produttive, Parlamento, gruppi sociali e diplomazia globale.
        </p>
      </div>

      {/* Selected Nation Highlight */}
      {current && (
        <div
          style={{
            background: 'rgba(22, 27, 34, 0.92)',
            border: '1px solid rgba(200, 174, 116, 0.42)',
            borderRadius: 8,
            padding: '12px 14px',
          }}
        >
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
              <FlagBadge iso2={current.iso2} size={26} />
              <div>
                <div style={{ fontSize: 18, fontWeight: 700, color: '#ece7da' }}>{current.name}</div>
                <div style={{ fontSize: 11.5, color: '#9aa4ae' }}>
                  {current.capital} · {current.governmentType}
                </div>
              </div>
            </div>
            <div style={{ textAlign: 'right' }}>
              <div style={{ fontSize: 10, color: '#9aa4ae' }}>PIL 2026</div>
              <div className="num" style={{ fontSize: 16, fontWeight: 700, color: '#d4bd85' }}>
                {formatBillions(current.gdpB)}
              </div>
            </div>
          </div>

          <div className="num" style={{ display: 'grid', gridTemplateColumns: 'repeat(4, 1fr)', gap: 6, marginTop: 10, fontSize: 11 }}>
            <div style={{ background: 'rgba(13, 17, 21, 0.72)', padding: '5px 7px', borderRadius: 5, border: '1px solid rgba(155, 166, 178, 0.12)' }}>
              <div style={{ fontSize: 9.5, color: '#7c8691' }}>Popol.</div>
              <div style={{ fontWeight: 700, color: '#dde1e6' }}>{current.populationM.toFixed(1)}M</div>
            </div>
            <div style={{ background: 'rgba(13, 17, 21, 0.72)', padding: '5px 7px', borderRadius: 5, border: '1px solid rgba(155, 166, 178, 0.12)' }}>
              <div style={{ fontSize: 9.5, color: '#7c8691' }}>Debito/PIL</div>
              <div style={{ fontWeight: 700, color: current.debtToGdpPct > 120 ? '#c9a359' : '#dde1e6' }}>
                {current.debtToGdpPct.toFixed(0)}%
              </div>
            </div>
            <div style={{ background: 'rgba(13, 17, 21, 0.72)', padding: '5px 7px', borderRadius: 5, border: '1px solid rgba(155, 166, 178, 0.12)' }}>
              <div style={{ fontSize: 9.5, color: '#7c8691' }}>Energia</div>
              <div style={{ fontWeight: 700, color: current.energyReserveRatio < 0.96 ? '#c76868' : '#74a882' }}>
                {Math.round(current.energyReserveRatio * 100)}%
              </div>
            </div>
            <div style={{ background: 'rgba(13, 17, 21, 0.72)', padding: '5px 7px', borderRadius: 5, border: '1px solid rgba(155, 166, 178, 0.12)' }}>
              <div style={{ fontSize: 9.5, color: '#7c8691' }}>Spread</div>
              <div style={{ fontWeight: 700, color: '#9ab4c8' }}>{Math.round(current.spreadBps)}</div>
            </div>
          </div>

          {currentLeader && (
            <div
              style={{
                display: 'flex',
                alignItems: 'center',
                gap: 10,
                marginTop: 10,
                paddingTop: 9,
                borderTop: '1px solid rgba(155, 166, 178, 0.14)',
              }}
            >
              <PoliticianPortrait politician={currentLeader} iso2={current.iso2} size={46} />
              <div style={{ minWidth: 0, flex: 1 }}>
                <div style={{ fontSize: 9.5, fontWeight: 700, textTransform: 'uppercase', letterSpacing: '0.06em', color: '#c8ae74' }}>
                  {currentLeader.roleTitle}
                </div>
                <div style={{ fontSize: 13.5, fontWeight: 700, color: '#ece7da' }}>
                  {currentLeader.firstName} {currentLeader.lastName}{' '}
                  <span style={{ fontSize: 11, fontWeight: 500, color: '#9aa4ae' }}>({currentLeader.age} anni)</span>
                </div>
                <div style={{ fontSize: 10.5, color: '#9aa4ae', whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>
                  {currentLeader.ideologyLabel}
                </div>
              </div>
            </div>
          )}
        </div>
      )}

      {/* Role Selector */}
      <div>
        <div style={{ fontSize: 11, fontWeight: 700, textTransform: 'uppercase', letterSpacing: '0.07em', color: '#94a3b8', marginBottom: 6 }}>
          Ruolo di Partenza
        </div>
        <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 8 }}>
          <button
            className={`btn ${selectedRole === 'government' ? 'btn-primary' : 'btn-ghost'}`}
            style={{ padding: '10px 10px', flexDirection: 'column', alignItems: 'flex-start', gap: 3, whiteSpace: 'normal', height: 'auto' }}
            onClick={() => onSelectRole('government')}
          >
            <div style={{ display: 'flex', alignItems: 'center', gap: 6, fontWeight: 700, fontSize: 12.5 }}>
              <Shield size={14} /> Governo
            </div>
            <span style={{ fontSize: 10.5, opacity: 0.85, fontWeight: 400, textAlign: 'left', lineHeight: 1.35 }}>
              Controlli bilancio, tasse, energia, leggi e diplomazia.
            </span>
          </button>
          <button
            className={`btn ${selectedRole === 'opposition' ? 'btn-primary' : 'btn-ghost'}`}
            style={{ padding: '10px 10px', flexDirection: 'column', alignItems: 'flex-start', gap: 3, whiteSpace: 'normal', height: 'auto' }}
            onClick={() => onSelectRole('opposition')}
          >
            <div style={{ display: 'flex', alignItems: 'center', gap: 6, fontWeight: 700, fontSize: 12.5 }}>
              <Users size={14} /> Opposizione
            </div>
            <span style={{ fontSize: 10.5, opacity: 0.85, fontWeight: 400, textAlign: 'left', lineHeight: 1.35 }}>
              Costruisci consenso, sfiducia il governo e vinci le elezioni!
            </span>
          </button>
        </div>
      </div>

      {/* Action Buttons */}
      <div style={{ display: 'flex', gap: 8 }}>
        <button
          className="btn btn-primary"
          style={{ flex: 1, justifyContent: 'center', padding: '11px 16px', fontSize: 14, fontWeight: 700 }}
          onClick={onStartGame}
        >
          <Play size={16} /> Inizia Simulazione 2026
        </button>
        {saves.length > 0 && (
          <button className="btn btn-ghost" style={{ padding: '11px 13px' }} onClick={onOpenLoadModal}>
            <FolderOpen size={15} /> Carica ({saves.length})
          </button>
        )}
      </div>

      {/* Nation Search & Quick Pick */}
      <div style={{ display: 'flex', flexDirection: 'column', gap: 7, flex: 1 }}>
        <div style={{ position: 'relative' }}>
          <Search
            size={14}
            color="#64748b"
            style={{ position: 'absolute', left: 10, top: '50%', transform: 'translateY(-50%)' }}
          />
          <input
            type="text"
            placeholder="Cerca tra ~175 nazioni reali..."
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            style={{
              width: '100%',
              boxSizing: 'border-box',
              padding: '8px 10px 8px 32px',
              borderRadius: 6,
              background: 'rgba(16, 20, 25, 0.88)',
              border: '1px solid rgba(155, 166, 178, 0.22)',
              color: '#ece7da',
              fontSize: 12.5,
              outline: 'none',
            }}
          />
        </div>

        <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 6 }}>
          {displayedNations.map((n) => {
            const active = n.isoNum === selectedIso;
            return (
              <button
                key={n.isoNum}
                onClick={() => onSelectNation(n.isoNum)}
                style={{
                  cursor: 'pointer',
                  textAlign: 'left',
                  padding: '7px 9px',
                  borderRadius: 6,
                  background: active ? 'rgba(196, 172, 118, 0.16)' : 'rgba(22, 27, 34, 0.82)',
                  border: active
                    ? '1px solid rgba(200, 174, 116, 0.62)'
                    : '1px solid rgba(155, 166, 178, 0.16)',
                  color: '#ece7da',
                  display: 'flex',
                  alignItems: 'center',
                  gap: 8,
                }}
              >
                <FlagBadge iso2={n.iso2} size={16} />
                <div style={{ overflow: 'hidden' }}>
                  <div style={{ fontSize: 12, fontWeight: 600, whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>
                    {n.name}
                  </div>
                  <div className="num" style={{ fontSize: 10, color: '#9aa4ae' }}>
                    {formatBillions(n.gdpB)}
                  </div>
                </div>
              </button>
            );
          })}
        </div>
      </div>
    </div>
  );
};
