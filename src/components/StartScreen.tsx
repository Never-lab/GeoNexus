import React, { useEffect, useMemo, useState } from 'react';
import {
  AlertTriangle,
  Award,
  CheckCircle2,
  Compass,
  FolderOpen,
  Globe2,
  Keyboard,
  Play,
  Power,
  Search,
  Shield,
  SlidersHorizontal,
  Volume2,
  VolumeX,
} from 'lucide-react';
import {
  CampaignPlankId,
  CareerStartConfig,
  Nation,
  PlayerRole,
  SaveMeta,
} from '../engine/types';
import { formatBillions } from '../engine/constants';
import {
  CAMPAIGN_PLANKS,
  CAREER_PORTRAIT_PRESETS,
  MAX_CAMPAIGN_PLANKS,
  pickDefaultPlanksForParty,
} from '../engine/campaign';
import { PORTRAIT_ASSETS } from '../data/portraitRegistry';
import { getHeadOfGovernment } from '../data/politicians';
import { FlagBadge } from './FlagBadge';
import { PoliticianPortrait } from './PoliticianPortrait';
import { playNationSelect, playUiClick } from '../engine/audio';

export interface StartScreenProps {
  nations: Record<string, Nation>;
  featuredIsos: string[];
  selectedIso: string;
  selectedRole: PlayerRole;
  careerConfig: CareerStartConfig;
  saves: SaveMeta[];
  audioMuted: boolean;
  onToggleMute: () => void;
  onSelectNation: (isoNum: string) => void;
  onSelectRole: (role: PlayerRole) => void;
  onChangeCareerConfig: (next: CareerStartConfig) => void;
  onStartGame: () => void;
  onOpenLoadModal: () => void;
  onOpenSettings: () => void;
  onOpenControls: () => void;
  onQuitGame: () => void;
}

const WarRoomCrest: React.FC = () => (
  <svg
    width="52"
    height="52"
    viewBox="0 0 64 64"
    fill="none"
    aria-hidden="true"
    style={{ flexShrink: 0 }}
  >
    {/* Shield Outer Frame */}
    <path
      d="M32 4L54 12V30C54 45.2 44.6 55.4 32 60C19.4 55.4 10 45.2 10 30V12L32 4Z"
      fill="rgba(22, 28, 35, 0.96)"
      stroke="#c8ae74"
      strokeWidth="2"
    />
    {/* Inner Brass Rim */}
    <path
      d="M32 8.5L49.5 15V29.8C49.5 42.4 41.8 51.1 32 55C22.2 51.1 14.5 42.4 14.5 29.8V15L32 8.5Z"
      fill="rgba(200, 174, 116, 0.08)"
      stroke="rgba(200, 174, 116, 0.42)"
      strokeWidth="1.1"
    />
    {/* Strategic Globe Meridians */}
    <circle cx="32" cy="31" r="12.5" stroke="#c8ae74" strokeWidth="1.4" />
    <ellipse cx="32" cy="31" rx="6.2" ry="12.5" stroke="rgba(200, 174, 116, 0.65)" strokeWidth="1.1" />
    <line x1="19.5" y1="31" x2="44.5" y2="31" stroke="rgba(200, 174, 116, 0.65)" strokeWidth="1.1" />
    <line x1="21.5" y1="24.5" x2="42.5" y2="24.5" stroke="rgba(200, 174, 116, 0.45)" strokeWidth="0.9" />
    <line x1="21.5" y1="37.5" x2="42.5" y2="37.5" stroke="rgba(200, 174, 116, 0.45)" strokeWidth="0.9" />
    {/* Brass Star Crest */}
    <path
      d="M32 13L33.4 16.2L36.8 16.5L34.2 18.7L35 22L32 20.2L29 22L29.8 18.7L27.2 16.5L30.6 16.2L32 13Z"
      fill="#dfd0a6"
    />
  </svg>
);

export const StartScreen: React.FC<StartScreenProps> = ({
  nations,
  featuredIsos,
  selectedIso,
  selectedRole,
  careerConfig,
  saves,
  audioMuted,
  onToggleMute,
  onSelectNation,
  onSelectRole,
  onChangeCareerConfig,
  onStartGame,
  onOpenLoadModal,
  onOpenSettings,
  onOpenControls,
  onQuitGame,
}) => {
  const [view, setView] = useState<'main' | 'new_game'>('main');
  const [search, setSearch] = useState('');
  const [confirmQuit, setConfirmQuit] = useState(false);

  const current = nations[selectedIso] ?? Object.values(nations)[0];
  const currentLeader = current ? getHeadOfGovernment(current) : null;
  const latestSave = saves[0] ?? null;
  const totalNations = useMemo(() => Object.keys(nations).length, [nations]);

  // Keep chosen career party & suggested manifesto planks valid when switching nation
  useEffect(() => {
    if (!current || current.parties.length === 0) return;
    const exists = current.parties.some((p) => p.id === careerConfig.partyId);
    if (!exists) {
      const defaultOpp =
        current.parties.filter((p) => !p.inCoalition).sort((a, b) => b.supportPct - a.supportPct)[0] ??
        current.parties[0];
      if (defaultOpp) {
        onChangeCareerConfig({
          ...careerConfig,
          partyId: defaultOpp.id,
          initialPlanks: pickDefaultPlanksForParty(defaultOpp),
        });
      }
    }
  }, [current, careerConfig, onChangeCareerConfig]);

  const toggleStartPlank = (plankId: CampaignPlankId) => {
    const cur = careerConfig.initialPlanks;
    if (cur.includes(plankId)) {
      if (cur.length <= 1) return;
      onChangeCareerConfig({
        ...careerConfig,
        initialPlanks: cur.filter((id) => id !== plankId),
      });
    } else if (cur.length < MAX_CAMPAIGN_PLANKS) {
      onChangeCareerConfig({
        ...careerConfig,
        initialPlanks: [...cur, plankId],
      });
    }
  };

  const displayedNations = useMemo(() => {
    const q = search.trim().toLowerCase();
    if (!q) {
      return featuredIsos.map((iso) => nations[iso]).filter(Boolean);
    }
    return Object.values(nations)
      .filter(
        (n) =>
          n.name.toLowerCase().includes(q) ||
          n.continent.toLowerCase().includes(q) ||
          n.capital.toLowerCase().includes(q)
      )
      .sort((a, b) => b.gdpB - a.gdpB)
      .slice(0, 18);
  }, [nations, featuredIsos, search]);

  if (view === 'main') {
    return (
      <div
        className="main-menu-shell"
        style={{
          position: 'fixed',
          inset: 0,
          zIndex: 25,
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'flex-start',
          padding: '28px clamp(20px, 4.5vw, 56px)',
          background:
            'linear-gradient(90deg, rgba(11, 15, 20, 0.90) 0%, rgba(14, 19, 25, 0.66) 36%, rgba(14, 19, 25, 0.0) 68%)',
          pointerEvents: 'none',
        }}
      >
        <div
          style={{
            pointerEvents: 'auto',
            width: 'min(436px, calc(100vw - 32px))',
            maxHeight: 'calc(100vh - 48px)',
            overflowY: 'auto',
            borderRadius: 10,
            background: 'rgba(18, 23, 29, 0.96)',
            border: '1px solid rgba(200, 174, 116, 0.45)',
            boxShadow:
              '0 24px 64px rgba(0, 0, 0, 0.72), inset 0 1px 0 rgba(235, 228, 210, 0.08)',
            display: 'flex',
            flexDirection: 'column',
          }}
        >
          {/* Brass Crown Accent Strip */}
          <div
            style={{
              height: 3,
              background:
                'linear-gradient(90deg, rgba(200, 174, 116, 0.25), #c8ae74 50%, rgba(200, 174, 116, 0.25))',
            }}
          />

          {/* Title & Emblem */}
          <div
            style={{
              padding: '22px 24px 18px',
              borderBottom: '1px solid rgba(200, 174, 116, 0.2)',
              background:
                'linear-gradient(180deg, rgba(200, 174, 116, 0.09) 0%, rgba(18, 23, 29, 0) 100%)',
            }}
          >
            <div
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                gap: 6,
                fontSize: 10.5,
                fontWeight: 800,
                letterSpacing: '0.15em',
                textTransform: 'uppercase',
                color: '#c8ae74',
                marginBottom: 10,
              }}
            >
              <Compass size={13} /> Comando Strategico · 1 Gennaio 2026
            </div>

            <div style={{ display: 'flex', alignItems: 'center', gap: 14 }}>
              <WarRoomCrest />
              <div>
                <h1
                  style={{
                    margin: 0,
                    fontSize: 31,
                    fontWeight: 800,
                    letterSpacing: '0.02em',
                    lineHeight: 1.05,
                    fontFamily: 'Georgia, "Palatino Linotype", serif',
                    color: '#ece7da',
                  }}
                >
                  GeoNexus <span style={{ color: '#c8ae74' }}>2026</span>
                </h1>
                <p
                  style={{
                    margin: '5px 0 0',
                    fontSize: 12.5,
                    color: '#9ea8b3',
                    lineHeight: 1.4,
                  }}
                >
                  Simulatore Geopolitico, Economico e Parlamentare
                </p>
              </div>
            </div>

            <div
              className="num"
              style={{
                display: 'flex',
                alignItems: 'center',
                gap: 10,
                marginTop: 14,
                padding: '7px 10px',
                borderRadius: 6,
                background: 'rgba(13, 17, 22, 0.78)',
                border: '1px solid rgba(154, 165, 177, 0.14)',
                fontSize: 11,
                color: '#9ea8b3',
              }}
            >
              <Globe2 size={13} color="#c8ae74" />
              <span>{totalNations} Nazioni Sovrane</span>
              <span style={{ opacity: 0.4 }}>·</span>
              <span>Mappa Tattica 2D & Globo 3D</span>
            </div>
          </div>

          {/* Primary Command Buttons */}
          <div
            style={{
              padding: '18px 24px 16px',
              display: 'flex',
              flexDirection: 'column',
              gap: 9,
            }}
          >
            {/* 1. Nuova Partita */}
            <button
              className="btn btn-primary btn-block"
              style={{
                justifyContent: 'space-between',
                padding: '13px 16px',
                fontSize: 14.5,
                fontWeight: 700,
              }}
              onClick={() => {
                playUiClick();
                setConfirmQuit(false);
                setView('new_game');
              }}
            >
              <span style={{ display: 'inline-flex', alignItems: 'center', gap: 10 }}>
                <Play size={16} /> Nuova Partita
              </span>
              <span style={{ fontSize: 11, fontWeight: 600, opacity: 0.85 }}>
                Scegli Nazione
              </span>
            </button>

            {/* 2. Continua / Carica Partita */}
            <button
              className="btn btn-secondary btn-block"
              style={{
                justifyContent: 'space-between',
                padding: '11px 15px',
                height: 'auto',
              }}
              onClick={() => {
                playUiClick();
                setConfirmQuit(false);
                onOpenLoadModal();
              }}
            >
              <span style={{ display: 'flex', alignItems: 'center', gap: 10, textAlign: 'left', minWidth: 0 }}>
                <FolderOpen size={16} color="#c8ae74" style={{ flexShrink: 0 }} />
                <span style={{ display: 'flex', flexDirection: 'column', gap: 2, minWidth: 0 }}>
                  <span style={{ fontSize: 13.5, fontWeight: 700, color: '#ece7da' }}>
                    Continua / Carica Partita
                  </span>
                  <span
                    style={{
                      fontSize: 10.5,
                      fontWeight: 500,
                      color: '#9ea8b3',
                      whiteSpace: 'nowrap',
                      overflow: 'hidden',
                      textOverflow: 'ellipsis',
                    }}
                  >
                    {latestSave
                      ? `Ultima: ${latestSave.meta.nationName ?? latestSave.slot}${latestSave.meta.dateStr ? ` · ${latestSave.meta.dateStr}` : ''}`
                      : 'Nessun salvataggio locale presente'}
                  </span>
                </span>
              </span>
              <span className={`badge ${saves.length > 0 ? 'badge-cyan' : ''} num`}>
                {saves.length}
              </span>
            </button>

            {/* 3. Impostazioni */}
            <button
              className="btn btn-secondary btn-block"
              style={{ justifyContent: 'space-between', padding: '11px 15px' }}
              onClick={() => {
                playUiClick();
                setConfirmQuit(false);
                onOpenSettings();
              }}
            >
              <span style={{ display: 'inline-flex', alignItems: 'center', gap: 10, color: '#ece7da', fontSize: 13.5 }}>
                <SlidersHorizontal size={15} color="#c8ae74" /> Impostazioni
              </span>
              <span style={{ fontSize: 11, color: '#9ea8b3' }}>Audio & Grafica</span>
            </button>

            {/* 4. Comandi */}
            <button
              className="btn btn-secondary btn-block"
              style={{ justifyContent: 'space-between', padding: '11px 15px' }}
              onClick={() => {
                playUiClick();
                setConfirmQuit(false);
                onOpenControls();
              }}
            >
              <span style={{ display: 'inline-flex', alignItems: 'center', gap: 10, color: '#ece7da', fontSize: 13.5 }}>
                <Keyboard size={15} color="#c8ae74" /> Comandi
              </span>
              <span style={{ fontSize: 11, color: '#9ea8b3' }}>Tasti & Mappa</span>
            </button>

            <div className="divider" style={{ margin: '4px 0' }} />

            {/* 5. Esci dal Gioco (with clean inline confirmation) */}
            {confirmQuit ? (
              <div
                style={{
                  padding: '10px 12px',
                  borderRadius: 6,
                  background: 'rgba(194, 93, 93, 0.14)',
                  border: '1px solid rgba(194, 93, 93, 0.5)',
                  display: 'flex',
                  flexDirection: 'column',
                  gap: 8,
                }}
              >
                <div style={{ display: 'flex', alignItems: 'center', gap: 7, fontSize: 12, color: '#ece7da', fontWeight: 600 }}>
                  <AlertTriangle size={14} color="#c25d5d" />
                  Chiudere GeoNexus 2026?
                </div>
                <div style={{ display: 'flex', gap: 8 }}>
                  <button
                    className="btn btn-danger"
                    style={{ flex: 1 }}
                    onClick={() => {
                      playUiClick();
                      onQuitGame();
                    }}
                  >
                    Conferma Uscita
                  </button>
                  <button
                    className="btn btn-ghost"
                    onClick={() => {
                      playUiClick();
                      setConfirmQuit(false);
                    }}
                  >
                    Annulla
                  </button>
                </div>
              </div>
            ) : (
              <button
                className="btn btn-danger btn-block"
                style={{ justifyContent: 'flex-start', padding: '11px 15px', fontSize: 13.5 }}
                onClick={() => {
                  playUiClick();
                  setConfirmQuit(true);
                }}
              >
                <Power size={15} /> Esci dal Gioco
              </button>
            )}
          </div>

          {/* Subtle Footer */}
          <div
            style={{
              padding: '10px 20px',
              borderTop: '1px solid rgba(154, 165, 177, 0.14)',
              background: 'rgba(13, 17, 22, 0.72)',
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'space-between',
              fontSize: 11,
              color: '#707b87',
            }}
          >
            <span className="num">Edizione Desktop v1.1.0 · Offline</span>
            <button
              className="btn btn-ghost btn-sm"
              style={{ padding: '4px 8px', fontSize: 11 }}
              onClick={onToggleMute}
              title={audioMuted ? 'Riattiva audio' : 'Silenzia audio'}
            >
              {audioMuted ? <VolumeX size={13} color="#c25d5d" /> : <Volume2 size={13} color="#c8ae74" />}
              {audioMuted ? 'Muto' : 'Audio'}
            </button>
          </div>
        </div>
      </div>
    );
  }

  // Step 2: Nation & Role Setup (live map remains interactive on the right!)
  return (
    <div
      style={{
        position: 'fixed',
        top: 0,
        left: 0,
        bottom: 0,
        width: 476,
        maxWidth: '94vw',
        background:
          'linear-gradient(90deg, rgba(14, 18, 22, 0.97) 0%, rgba(18, 22, 27, 0.93) 88%, rgba(18, 22, 27, 0.0) 100%)',
        padding: '16px 26px 18px 22px',
        display: 'flex',
        flexDirection: 'column',
        gap: 10,
        zIndex: 25,
        overflowY: 'auto',
        overflowX: 'hidden',
      }}
    >
      {/* Back bar & Header */}
      <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
        <button
          className="btn btn-ghost btn-sm"
          style={{ padding: '5px 9px', color: '#dfd0a6' }}
          onClick={() => {
            playUiClick();
            setView('main');
          }}
        >
          ← Menu Principale
        </button>
        <div
          style={{
            display: 'inline-flex',
            alignItems: 'center',
            gap: 6,
            fontSize: 10.5,
            fontWeight: 700,
            letterSpacing: '0.12em',
            textTransform: 'uppercase',
            color: '#c8ae74',
          }}
        >
          <Globe2 size={13} /> 1 Gennaio 2026
        </div>
      </div>

      <div>
        <h1
          style={{
            margin: '0 0 2px',
            fontSize: 25,
            fontWeight: 800,
            letterSpacing: '0.02em',
            fontFamily: 'Georgia, "Palatino Linotype", serif',
            color: '#ece7da',
          }}
        >
          Nuova Partita · <span style={{ color: '#c8ae74' }}>GeoNexus 2026</span>
        </h1>
        <p style={{ margin: 0, fontSize: 12, color: '#9aa4ae', lineHeight: 1.4 }}>
          Seleziona una nazione dalla lista o cliccandola direttamente sulla mappa, poi scegli il ruolo.
        </p>
      </div>

      {/* Step 1: Nation Picker */}
      <div style={{ display: 'flex', flexDirection: 'column', gap: 7 }}>
        <div
          style={{
            fontSize: 11,
            fontWeight: 700,
            textTransform: 'uppercase',
            letterSpacing: '0.07em',
            color: '#94a3b8',
          }}
        >
          1. Nazione
        </div>
        <div style={{ position: 'relative' }}>
          <Search
            size={14}
            color="#64748b"
            style={{ position: 'absolute', left: 10, top: '50%', transform: 'translateY(-50%)' }}
          />
          <input
            type="text"
            placeholder="Cerca nazione, capitale o continente..."
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            style={{
              width: '100%',
              boxSizing: 'border-box',
              padding: '8px 10px 8px 32px',
              borderRadius: 6,
              background: 'rgba(16, 20, 25, 0.92)',
              border: '1px solid rgba(155, 166, 178, 0.22)',
              color: '#ece7da',
              fontSize: 12.5,
              outline: 'none',
            }}
          />
        </div>
        <div
          style={{
            display: 'grid',
            gridTemplateColumns: '1fr 1fr',
            gap: 6,
            maxHeight: 205,
            overflowY: 'auto',
            paddingRight: 2,
          }}
        >
          {displayedNations.map((n) => {
            const active = n.isoNum === selectedIso;
            return (
              <button
                key={n.isoNum}
                onClick={() => {
                  playNationSelect();
                  onSelectNation(n.isoNum);
                }}
                style={{
                  cursor: 'pointer',
                  textAlign: 'left',
                  padding: '7px 9px',
                  borderRadius: 6,
                  background: active ? 'rgba(196, 172, 118, 0.18)' : 'rgba(22, 27, 34, 0.88)',
                  border: active
                    ? '1px solid rgba(200, 174, 116, 0.68)'
                    : '1px solid rgba(155, 166, 178, 0.16)',
                  color: '#ece7da',
                  display: 'flex',
                  alignItems: 'center',
                  gap: 8,
                }}
              >
                <FlagBadge iso2={n.iso2} size={16} />
                <div style={{ overflow: 'hidden' }}>
                  <div
                    style={{
                      fontSize: 12,
                      fontWeight: 600,
                      whiteSpace: 'nowrap',
                      overflow: 'hidden',
                      textOverflow: 'ellipsis',
                    }}
                  >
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

      {/* Selected Nation Dossier Card */}
      {current && (
        <div
          style={{
            background: 'rgba(22, 27, 34, 0.94)',
            border: '1px solid rgba(200, 174, 116, 0.45)',
            borderRadius: 8,
            padding: '12px 14px',
          }}
        >
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: 10, minWidth: 0 }}>
              <FlagBadge iso2={current.iso2} size={26} />
              <div style={{ minWidth: 0 }}>
                <div style={{ fontSize: 18, fontWeight: 700, color: '#ece7da' }}>{current.name}</div>
                <div style={{ fontSize: 11.5, color: '#9aa4ae' }}>
                  {current.capital} · {current.governmentType}
                </div>
              </div>
            </div>
            <div style={{ textAlign: 'right', flexShrink: 0 }}>
              <div style={{ fontSize: 10, color: '#9aa4ae' }}>PIL 2026</div>
              <div className="num" style={{ fontSize: 16, fontWeight: 700, color: '#d4bd85' }}>
                {formatBillions(current.gdpB)}
              </div>
            </div>
          </div>

          <div
            className="num"
            style={{
              display: 'grid',
              gridTemplateColumns: 'repeat(3, 1fr)',
              gap: 6,
              marginTop: 10,
              fontSize: 11,
            }}
          >
            <div
              style={{
                background: 'rgba(13, 17, 21, 0.78)',
                padding: '5px 7px',
                borderRadius: 5,
                border: '1px solid rgba(155, 166, 178, 0.12)',
              }}
            >
              <div style={{ fontSize: 9.5, color: '#7c8691' }}>Debito/PIL</div>
              <div style={{ fontWeight: 700, color: current.debtToGdpPct > 120 ? '#c9a359' : '#dde1e6' }}>
                {current.debtToGdpPct.toFixed(0)}%
              </div>
            </div>
            <div
              style={{
                background: 'rgba(13, 17, 21, 0.78)',
                padding: '5px 7px',
                borderRadius: 5,
                border: '1px solid rgba(155, 166, 178, 0.12)',
              }}
            >
              <div style={{ fontSize: 9.5, color: '#7c8691' }}>Energia</div>
              <div style={{ fontWeight: 700, color: current.energyReserveRatio < 0.96 ? '#c76868' : '#74a882' }}>
                {Math.round(current.energyReserveRatio * 100)}%
              </div>
            </div>
            <div
              style={{
                background: 'rgba(13, 17, 21, 0.78)',
                padding: '5px 7px',
                borderRadius: 5,
                border: '1px solid rgba(155, 166, 178, 0.12)',
              }}
            >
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
                <div
                  style={{
                    fontSize: 9.5,
                    fontWeight: 700,
                    textTransform: 'uppercase',
                    letterSpacing: '0.06em',
                    color: '#c8ae74',
                  }}
                >
                  {currentLeader.roleTitle}
                </div>
                <div style={{ fontSize: 13.5, fontWeight: 700, color: '#ece7da' }}>
                  {currentLeader.firstName} {currentLeader.lastName}{' '}
                  <span style={{ fontSize: 11, fontWeight: 500, color: '#9aa4ae' }}>
                    ({currentLeader.age} anni)
                  </span>
                </div>
                <div
                  style={{
                    fontSize: 10.5,
                    color: '#9aa4ae',
                    whiteSpace: 'nowrap',
                    overflow: 'hidden',
                    textOverflow: 'ellipsis',
                  }}
                >
                  {currentLeader.ideologyLabel}
                </div>
              </div>
            </div>
          )}
        </div>
      )}

      {/* Step 2: Role & Career Mode Selection */}
      <div>
        <div
          style={{
            fontSize: 11,
            fontWeight: 700,
            textTransform: 'uppercase',
            letterSpacing: '0.07em',
            color: '#94a3b8',
            marginBottom: 6,
          }}
        >
          2. Come vuoi iniziare?
        </div>
        <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 8 }}>
          <button
            className={`btn ${selectedRole === 'government' && !careerConfig.enabled ? 'btn-primary' : 'btn-secondary'}`}
            style={{
              padding: '10px 10px',
              flexDirection: 'column',
              alignItems: 'flex-start',
              gap: 3,
              whiteSpace: 'normal',
              height: 'auto',
            }}
            onClick={() => {
              playUiClick();
              onSelectRole('government');
              onChangeCareerConfig({ ...careerConfig, enabled: false });
            }}
          >
            <div style={{ display: 'flex', alignItems: 'center', gap: 6, fontWeight: 700, fontSize: 12.5 }}>
              <Shield size={14} /> Governo Subito
            </div>
            <span style={{ fontSize: 10.5, fontWeight: 400, textAlign: 'left', lineHeight: 1.35 }}>
              Comandi subito l’esecutivo: bilancio, tasse, energia, leggi e guerra.
            </span>
          </button>
          <button
            className={`btn ${careerConfig.enabled ? 'btn-primary' : 'btn-secondary'}`}
            style={{
              padding: '10px 10px',
              flexDirection: 'column',
              alignItems: 'flex-start',
              gap: 3,
              whiteSpace: 'normal',
              height: 'auto',
            }}
            onClick={() => {
              playUiClick();
              onSelectRole('opposition');
              onChangeCareerConfig({ ...careerConfig, enabled: true });
            }}
          >
            <div style={{ display: 'flex', alignItems: 'center', gap: 6, fontWeight: 700, fontSize: 12.5 }}>
              <Award size={14} /> Carriera da Politico
            </div>
            <span style={{ fontSize: 10.5, fontWeight: 400, textAlign: 'left', lineHeight: 1.35 }}>
              Crea il tuo leader, scegli idee di propaganda e vinci le elezioni!
            </span>
          </button>
        </div>

        {/* Political Career Customization Box */}
        {careerConfig.enabled && current && (
          <div
            style={{
              marginTop: 9,
              background: 'rgba(20, 25, 32, 0.94)',
              border: '1px solid rgba(200, 174, 116, 0.48)',
              borderRadius: 8,
              padding: '10px 12px',
              display: 'flex',
              flexDirection: 'column',
              gap: 9,
            }}
          >
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
              <span style={{ fontSize: 11, fontWeight: 800, textTransform: 'uppercase', color: '#c8ae74', letterSpacing: '0.06em' }}>
                Profilo del Tuo Politico
              </span>
              <span style={{ fontSize: 10, color: '#85be93', fontWeight: 700 }}>
                Elezioni tra 180 giorni
              </span>
            </div>

            {/* Fictional Name Inputs */}
            <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 6 }}>
              <input
                type="text"
                value={careerConfig.firstName}
                onChange={(e) =>
                  onChangeCareerConfig({ ...careerConfig, firstName: e.target.value })
                }
                placeholder="Nome (fittizio)"
                aria-label="Nome del tuo politico"
                style={{
                  padding: '6px 9px',
                  borderRadius: 5,
                  background: 'rgba(13, 17, 22, 0.9)',
                  border: '1px solid rgba(155, 166, 178, 0.24)',
                  color: '#ece7da',
                  fontSize: 12,
                  outline: 'none',
                }}
              />
              <input
                type="text"
                value={careerConfig.lastName}
                onChange={(e) =>
                  onChangeCareerConfig({ ...careerConfig, lastName: e.target.value })
                }
                placeholder="Cognome (fittizio)"
                aria-label="Cognome del tuo politico"
                style={{
                  padding: '6px 9px',
                  borderRadius: 5,
                  background: 'rgba(13, 17, 22, 0.9)',
                  border: '1px solid rgba(155, 166, 178, 0.24)',
                  color: '#ece7da',
                  fontSize: 12,
                  outline: 'none',
                }}
              />
            </div>

            {/* HOI4 Portrait Picker */}
            <div>
              <div style={{ fontSize: 10, color: '#9aa4ae', marginBottom: 4 }}>
                Volto Ufficiale (dipinto stile dossier)
              </div>
              <div style={{ display: 'grid', gridTemplateColumns: 'repeat(8, 1fr)', gap: 5 }}>
                {CAREER_PORTRAIT_PRESETS.map((preset) => {
                  const selected = careerConfig.portraitKey === preset.key;
                  const imgUrl = PORTRAIT_ASSETS[preset.key];
                  return (
                    <button
                      key={preset.key}
                      type="button"
                      title={preset.label}
                      onClick={() => {
                        playUiClick();
                        onChangeCareerConfig({
                          ...careerConfig,
                          portraitKey: preset.key,
                          gender: preset.gender,
                        });
                      }}
                      style={{
                        padding: 0,
                        borderRadius: 5,
                        overflow: 'hidden',
                        aspectRatio: '1 / 1',
                        border: selected
                          ? '2px solid #c8ae74'
                          : '1px solid rgba(155, 166, 178, 0.22)',
                        cursor: 'pointer',
                        background: '#141920',
                      }}
                    >
                      {imgUrl && (
                        <img
                          src={imgUrl}
                          alt={preset.label}
                          style={{ width: '100%', height: '100%', objectFit: 'cover', display: 'block' }}
                        />
                      )}
                    </button>
                  );
                })}
              </div>
            </div>

            {/* Party Picker */}
            <div>
              <div style={{ fontSize: 10, color: '#9aa4ae', marginBottom: 4 }}>
                Partito & Ideologia in {current.name}
              </div>
              <div style={{ display: 'flex', flexWrap: 'wrap', gap: 5 }}>
                {current.parties.map((party) => {
                  const active = careerConfig.partyId === party.id;
                  return (
                    <button
                      key={party.id}
                      type="button"
                      onClick={() => {
                        playUiClick();
                        onChangeCareerConfig({
                          ...careerConfig,
                          partyId: party.id,
                          initialPlanks: pickDefaultPlanksForParty(party),
                        });
                      }}
                      style={{
                        display: 'inline-flex',
                        alignItems: 'center',
                        gap: 5,
                        padding: '4px 8px',
                        borderRadius: 5,
                        fontSize: 11,
                        fontWeight: active ? 700 : 500,
                        color: active ? '#f2e8cc' : '#cbd5e1',
                        background: active
                          ? 'rgba(200, 174, 116, 0.2)'
                          : 'rgba(13, 17, 22, 0.8)',
                        border: active
                          ? '1px solid rgba(200, 174, 116, 0.7)'
                          : '1px solid rgba(155, 166, 178, 0.18)',
                        cursor: 'pointer',
                      }}
                    >
                      <span
                        style={{
                          width: 7,
                          height: 7,
                          borderRadius: '50%',
                          background: party.color,
                        }}
                      />
                      {party.shortName}
                      <span className="num" style={{ fontSize: 9.5, opacity: 0.75 }}>
                        {party.supportPct.toFixed(0)}%
                      </span>
                    </button>
                  );
                })}
              </div>
            </div>

            {/* Initial 3 Propaganda Ideas Picker */}
            <div>
              <div style={{ fontSize: 10, color: '#9aa4ae', marginBottom: 4 }}>
                Idee di Propaganda Iniziali ({careerConfig.initialPlanks.length}/{MAX_CAMPAIGN_PLANKS})
              </div>
              <div style={{ display: 'flex', flexWrap: 'wrap', gap: 4 }}>
                {CAMPAIGN_PLANKS.map((plank) => {
                  const active = careerConfig.initialPlanks.includes(plank.id);
                  return (
                    <button
                      key={plank.id}
                      type="button"
                      onClick={() => {
                        playUiClick();
                        toggleStartPlank(plank.id);
                      }}
                      style={{
                        display: 'inline-flex',
                        alignItems: 'center',
                        gap: 4,
                        padding: '3px 7px',
                        borderRadius: 4,
                        fontSize: 10.5,
                        fontWeight: active ? 700 : 500,
                        color: active ? '#f2e8cc' : '#9aa4ae',
                        background: active
                          ? 'rgba(110, 168, 125, 0.2)'
                          : 'rgba(13, 17, 22, 0.72)',
                        border: active
                          ? '1px solid rgba(110, 168, 125, 0.65)'
                          : '1px solid rgba(155, 166, 178, 0.16)',
                        cursor: 'pointer',
                      }}
                    >
                      {active && <CheckCircle2 size={10} color="#85be93" />}
                      {plank.shortTitle}
                    </button>
                  );
                })}
              </div>
            </div>
          </div>
        )}
      </div>

      {/* Prominent Start Button */}
      <div style={{ display: 'flex', gap: 8, marginTop: 2 }}>
        <button
          className="btn btn-primary"
          style={{
            flex: 1,
            justifyContent: 'center',
            padding: '12px 16px',
            fontSize: 14,
            fontWeight: 700,
          }}
          onClick={() => {
            playUiClick();
            onStartGame();
          }}
        >
          <Play size={16} /> Inizia Simulazione 2026
        </button>
        {saves.length > 0 && (
          <button
            className="btn btn-secondary"
            style={{ padding: '12px 13px' }}
            onClick={() => {
              playUiClick();
              onOpenLoadModal();
            }}
          >
            <FolderOpen size={15} /> Carica ({saves.length})
          </button>
        )}
      </div>
    </div>
  );
};
