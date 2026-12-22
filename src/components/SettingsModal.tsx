import React, { useEffect, useState } from 'react';
import {
  Gauge,
  Keyboard,
  Monitor,
  RotateCcw,
  SlidersHorizontal,
  Volume2,
  VolumeX,
  X,
} from 'lucide-react';
import { DisplayMode, GameSettings, GraphicsQuality } from '../engine/settings';
import { playTestSound, playUiClick } from '../engine/audio';

export type SettingsTab = 'audio' | 'graphics' | 'controls';

export interface SettingsModalProps {
  settings: GameSettings;
  initialTab?: SettingsTab;
  onChangeSettings: (next: GameSettings) => void;
  onResetDefaults: () => void;
  onClose: () => void;
}

interface DisplayModeOption {
  id: DisplayMode;
  label: string;
  tag: string;
  desc: string;
}

const DISPLAY_MODE_OPTIONS: DisplayModeOption[] = [
  {
    id: 'fullscreen',
    label: 'Schermo Intero',
    tag: 'Predefinita',
    desc: 'Occupa tutto il monitor a schermo intero per la massima immersione.',
  },
  {
    id: 'borderless',
    label: 'Finestra Senza Bordi',
    tag: 'Alt+Tab Rapido',
    desc: 'Copre l’intero schermo senza bordi per passare subito ad altre app.',
  },
  {
    id: 'windowed',
    label: 'In Finestra',
    tag: 'Ridimensionabile',
    desc: 'Finestra desktop ridimensionabile con barra di controllo in alto.',
  },
];

interface QualityOption {
  id: GraphicsQuality;
  label: string;
  tag: string;
  desc: string;
}

const QUALITY_OPTIONS: QualityOption[] = [
  {
    id: 'high',
    label: 'Alta',
    tag: 'Dettaglio Max',
    desc: 'Rilievi, vignettatura e confini vettoriali nitidi ad alta definizione.',
  },
  {
    id: 'balanced',
    label: 'Bilanciata',
    tag: 'Consigliata',
    desc: 'Ottimo equilibrio tra nitidezza cartografica e fluidità (DPR fino a 1.25x).',
  },
  {
    id: 'performance',
    label: 'Prestazioni Max',
    tag: 'Max FPS',
    desc: 'Priorità assoluta al frame rate: DPR 1x, effetti decorativi disattivati.',
  },
];

interface ControlEntry {
  keys: string[];
  action: string;
  detail: string;
}

const MAP_CONTROLS: ControlEntry[] = [
  {
    keys: ['Trascina Sx'],
    action: 'Sposta Mappa / Ruota Globo',
    detail: 'Trascina con il tasto sinistro del mouse per esplorare il mondo.',
  },
  {
    keys: ['Rotella'],
    action: 'Zoom sul Cursore',
    detail: 'Avvicina o allontana la visuale mantenendo il punto sotto il cursore.',
  },
  {
    keys: ['Doppio Clic'],
    action: 'Zoom Rapido',
    detail: 'Centra e ingrandisce rapidamente sull’area selezionata.',
  },
  {
    keys: ['W', 'A', 'S', 'D'],
    action: 'Navigazione Tastiera',
    detail: 'Scorrimento fluido della mappa (funziona anche con le Frecce).',
  },
  {
    keys: ['Frecce'],
    action: 'Scorrimento Direzionale',
    detail: 'Alternativa a WASD per spostare la camera sulla mappa.',
  },
  {
    keys: ['Clic Nazione'],
    action: 'Ispezione & Dossier',
    detail: 'Apre la scheda diplomatica estera o il pannello della tua nazione.',
  },
];

const SIM_CONTROLS: ControlEntry[] = [
  {
    keys: ['Spazio'],
    action: 'Pausa / Riprendi',
    detail: 'Ferma o riavvia istantaneamente lo scorrimento dei giorni.',
  },
  {
    keys: ['1', '2', '3', '4'],
    action: 'Velocità 1x – 8x',
    detail: 'Imposta la velocità della simulazione (1=1x, 2=2x, 3=4x, 4=8x).',
  },
  {
    keys: ['Esc'],
    action: 'Chiudi Pannelli / Menu Pausa',
    detail: 'Chiude le finestre aperte oppure apre/chiude il Menu di Pausa.',
  },
  {
    keys: ['F11', 'Alt+Invio'],
    action: 'Schermo Intero / Finestra',
    detail: 'Alterna rapidamente tra modalità Schermo Intero e In Finestra.',
  },
];

const kbdStyle: React.CSSProperties = {
  display: 'inline-flex',
  alignItems: 'center',
  justifyContent: 'center',
  minWidth: 26,
  padding: '3px 7px',
  borderRadius: 4,
  background: 'rgba(14, 18, 24, 0.96)',
  border: '1px solid rgba(200, 174, 116, 0.42)',
  boxShadow: 'inset 0 -1px 0 rgba(0, 0, 0, 0.6)',
  color: '#e5d4a6',
  fontSize: 11,
  fontWeight: 700,
  fontFamily: '"Cascadia Code", "JetBrains Mono", Consolas, monospace',
  letterSpacing: '0.02em',
  whiteSpace: 'nowrap',
};

export const SettingsModal: React.FC<SettingsModalProps> = ({
  settings,
  initialTab = 'audio',
  onChangeSettings,
  onResetDefaults,
  onClose,
}) => {
  const [activeTab, setActiveTab] = useState<SettingsTab>(initialTab);
  const [testNotice, setTestNotice] = useState<string | null>(null);

  useEffect(() => {
    setActiveTab(initialTab);
  }, [initialTab]);

  const updateAudio = (patch: Partial<GameSettings['audio']>) => {
    onChangeSettings({
      ...settings,
      audio: { ...settings.audio, ...patch },
    });
  };

  const updateGraphics = (patch: Partial<GameSettings['graphics']>) => {
    onChangeSettings({
      ...settings,
      graphics: { ...settings.graphics, ...patch },
    });
  };

  const handleTestSound = () => {
    if (settings.audio.muted || settings.audio.masterVolume <= 0.01 || settings.audio.sfxVolume <= 0.01) {
      setTestNotice('Audio silenziato: disattiva il Muto o alza il volume per ascoltare.');
      return;
    }
    playTestSound();
    setTestNotice('Segnale acustico sala operativa riprodotto.');
    window.setTimeout(() => {
      setTestNotice((prev) =>
        prev === 'Segnale acustico sala operativa riprodotto.' ? null : prev
      );
    }, 2400);
  };

  const switchTab = (tab: SettingsTab) => {
    playUiClick();
    setActiveTab(tab);
  };

  return (
    <div
      className="modal-backdrop"
      style={{ zIndex: 92 }}
      onClick={(e) => {
        if (e.target === e.currentTarget) {
          playUiClick();
          onClose();
        }
      }}
    >
      <div
        className="modal-dialog modal-dialog--wide settings-modal"
        role="dialog"
        aria-modal="true"
        aria-label="Impostazioni e Comandi"
        style={{
          width: 'min(680px, calc(100vw - 32px))',
          background: 'rgba(18, 23, 29, 0.98)',
          border: '1px solid rgba(200, 174, 116, 0.44)',
        }}
      >
        {/* Header */}
        <div
          className="modal-header"
          style={{
            background:
              'linear-gradient(180deg, rgba(200, 174, 116, 0.11), rgba(18, 23, 29, 0.1))',
            padding: '15px 20px 13px',
            alignItems: 'center',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: 11 }}>
            <div
              style={{
                width: 34,
                height: 34,
                borderRadius: 6,
                background: 'rgba(200, 174, 116, 0.14)',
                border: '1px solid rgba(200, 174, 116, 0.42)',
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center',
                color: '#d4bd85',
                flexShrink: 0,
              }}
            >
              <SlidersHorizontal size={17} />
            </div>
            <div>
              <div
                style={{
                  fontSize: 10,
                  fontWeight: 700,
                  letterSpacing: '0.12em',
                  textTransform: 'uppercase',
                  color: '#c8ae74',
                }}
              >
                Configurazione Comando
              </div>
              <h2
                className="modal-title"
                style={{
                  margin: 0,
                  fontSize: 18,
                  fontFamily: 'Georgia, "Palatino Linotype", serif',
                  color: '#ece7da',
                }}
              >
                Impostazioni & Comandi
              </h2>
            </div>
          </div>

          <button
            className="btn btn-ghost btn-icon"
            onClick={() => {
              playUiClick();
              onClose();
            }}
            title="Chiudi Impostazioni (Esc)"
            aria-label="Chiudi Impostazioni"
          >
            <X size={17} />
          </button>
        </div>

        {/* Navigation Tabs */}
        <div
          style={{
            padding: '12px 20px 0',
            background: 'rgba(15, 19, 24, 0.55)',
          }}
        >
          <div className="tabs" role="tablist">
            <button
              role="tab"
              aria-selected={activeTab === 'audio'}
              className={`tab-btn ${activeTab === 'audio' ? 'active' : ''}`}
              style={{ display: 'inline-flex', alignItems: 'center', justifyContent: 'center', gap: 7, padding: '8px 12px' }}
              onClick={() => switchTab('audio')}
            >
              {settings.audio.muted ? <VolumeX size={14} /> : <Volume2 size={14} />}
              Audio
            </button>
            <button
              role="tab"
              aria-selected={activeTab === 'graphics'}
              className={`tab-btn ${activeTab === 'graphics' ? 'active' : ''}`}
              style={{ display: 'inline-flex', alignItems: 'center', justifyContent: 'center', gap: 7, padding: '8px 12px' }}
              onClick={() => switchTab('graphics')}
            >
              <Monitor size={14} />
              Grafica & FPS
            </button>
            <button
              role="tab"
              aria-selected={activeTab === 'controls'}
              className={`tab-btn ${activeTab === 'controls' ? 'active' : ''}`}
              style={{ display: 'inline-flex', alignItems: 'center', justifyContent: 'center', gap: 7, padding: '8px 12px' }}
              onClick={() => switchTab('controls')}
            >
              <Keyboard size={14} />
              Comandi
            </button>
          </div>
        </div>

        {/* Body */}
        <div className="modal-body" style={{ padding: '16px 20px 18px', gap: 12 }}>
          {activeTab === 'audio' && (
            <>
              {/* Master Mute Toggle */}
              <div
                className="panel-card"
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'space-between',
                  gap: 12,
                  borderColor: settings.audio.muted
                    ? 'rgba(194, 93, 93, 0.45)'
                    : 'rgba(110, 168, 125, 0.35)',
                }}
              >
                <div>
                  <div style={{ fontSize: 13, fontWeight: 700, color: '#ece7da' }}>
                    Muto Totale
                  </div>
                  <div style={{ fontSize: 11.5, color: '#9ea8b3', marginTop: 2 }}>
                    Silenzia immediatamente musica ambientale ed effetti tattici dell’interfaccia.
                  </div>
                </div>
                <button
                  className={`btn ${settings.audio.muted ? 'btn-danger' : 'btn-emerald'}`}
                  style={{ minWidth: 132 }}
                  onClick={() => {
                    const nextMuted = !settings.audio.muted;
                    updateAudio({ muted: nextMuted });
                    if (!nextMuted) {
                      window.setTimeout(() => playUiClick(), 20);
                    }
                  }}
                >
                  {settings.audio.muted ? <VolumeX size={14} /> : <Volume2 size={14} />}
                  {settings.audio.muted ? 'Muto Attivo' : 'Audio Attivo'}
                </button>
              </div>

              {/* Volume Sliders */}
              <div
                style={{
                  display: 'flex',
                  flexDirection: 'column',
                  gap: 10,
                  opacity: settings.audio.muted ? 0.52 : 1,
                  transition: 'opacity 160ms ease',
                }}
              >
                <div className="slider-group">
                  <div className="slider-header">
                    <div>
                      <div className="slider-label">Volume Generale</div>
                      <div className="slider-hint">Controlla l’uscita complessiva di GeoNexus 2026</div>
                    </div>
                    <span className="slider-value num">
                      {Math.round(settings.audio.masterVolume * 100)}%
                    </span>
                  </div>
                  <input
                    type="range"
                    className="geo-slider"
                    min={0}
                    max={100}
                    step={1}
                    value={Math.round(settings.audio.masterVolume * 100)}
                    onChange={(e) =>
                      updateAudio({ masterVolume: Number(e.target.value) / 100 })
                    }
                  />
                </div>

                <div className="slider-group">
                  <div className="slider-header">
                    <div>
                      <div className="slider-label">Musica / Ambience</div>
                      <div className="slider-hint">
                        Sottofondo armonico da sala operativa (sintesi locale offline)
                      </div>
                    </div>
                    <span className="slider-value num">
                      {Math.round(settings.audio.musicVolume * 100)}%
                    </span>
                  </div>
                  <input
                    type="range"
                    className="geo-slider"
                    min={0}
                    max={100}
                    step={1}
                    value={Math.round(settings.audio.musicVolume * 100)}
                    onChange={(e) =>
                      updateAudio({ musicVolume: Number(e.target.value) / 100 })
                    }
                  />
                </div>

                <div className="slider-group">
                  <div className="slider-header">
                    <div>
                      <div className="slider-label">Effetti UI</div>
                      <div className="slider-hint">
                        Click tattici, selezione nazioni, pausa e notifiche di crisi
                      </div>
                    </div>
                    <span className="slider-value num">
                      {Math.round(settings.audio.sfxVolume * 100)}%
                    </span>
                  </div>
                  <input
                    type="range"
                    className="geo-slider"
                    min={0}
                    max={100}
                    step={1}
                    value={Math.round(settings.audio.sfxVolume * 100)}
                    onChange={(e) =>
                      updateAudio({ sfxVolume: Number(e.target.value) / 100 })
                    }
                  />
                </div>
              </div>

              {/* Sound Test Row */}
              <div
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'space-between',
                  gap: 10,
                  paddingTop: 4,
                }}
              >
                <div style={{ fontSize: 11.5, color: testNotice ? '#dfd0a6' : '#707b87' }}>
                  {testNotice ?? 'Motore audio Web Audio offline attivo — nessun file esterno richiesto.'}
                </div>
                <button className="btn btn-secondary" onClick={handleTestSound}>
                  <Volume2 size={14} /> Test Suono
                </button>
              </div>
            </>
          )}

          {activeTab === 'graphics' && (
            <>
              {/* Display Mode Selector */}
              <div className="panel-card" style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
                <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
                  <div>
                    <div style={{ fontSize: 13, fontWeight: 700, color: '#ece7da' }}>
                      Modalità Schermo
                    </div>
                    <div style={{ fontSize: 11.5, color: '#9ea8b3', marginTop: 2 }}>
                      Scegli come visualizzare il gioco all’avvio e durante la partita.
                    </div>
                  </div>
                  <span className="badge badge-cyan">
                    <Monitor size={11} /> F11 / Alt+Invio
                  </span>
                </div>

                <div style={{ display: 'grid', gridTemplateColumns: 'repeat(3, minmax(0, 1fr))', gap: 8 }}>
                  {DISPLAY_MODE_OPTIONS.map((opt) => {
                    const active = settings.graphics.displayMode === opt.id;
                    return (
                      <button
                        key={opt.id}
                        onClick={() => {
                          playUiClick();
                          updateGraphics({ displayMode: opt.id });
                        }}
                        style={{
                          textAlign: 'left',
                          padding: '10px 11px',
                          borderRadius: 6,
                          background: active
                            ? 'rgba(200, 174, 116, 0.16)'
                            : 'rgba(15, 19, 24, 0.85)',
                          border: active
                            ? '1px solid rgba(200, 174, 116, 0.65)'
                            : '1px solid rgba(154, 165, 177, 0.18)',
                          display: 'flex',
                          flexDirection: 'column',
                          gap: 4,
                          transition: 'border-color 140ms ease, background-color 140ms ease',
                        }}
                      >
                        <div
                          style={{
                            display: 'flex',
                            alignItems: 'center',
                            justifyContent: 'space-between',
                            gap: 6,
                          }}
                        >
                          <span style={{ fontSize: 12.5, fontWeight: 700, color: '#ece7da' }}>
                            {opt.label}
                          </span>
                        </div>
                        <span
                          style={{
                            fontSize: 9.5,
                            fontWeight: 700,
                            textTransform: 'uppercase',
                            color: active ? '#e5d4a6' : '#7c8691',
                          }}
                        >
                          {opt.tag}
                        </span>
                        <span style={{ fontSize: 11, color: '#9ea8b3', lineHeight: 1.35 }}>
                          {opt.desc}
                        </span>
                      </button>
                    );
                  })}
                </div>
              </div>

              {/* Quality Preset Selector */}
              <div className="panel-card" style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
                <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
                  <div>
                    <div style={{ fontSize: 13, fontWeight: 700, color: '#ece7da' }}>
                      Qualità Mappa
                    </div>
                    <div style={{ fontSize: 11.5, color: '#9ea8b3', marginTop: 2 }}>
                      Bilancia fedeltà visiva e fluidità durante scorrimento e zoom.
                    </div>
                  </div>
                  <span className="badge badge-cyan">
                    <Gauge size={11} /> Applicazione istantanea
                  </span>
                </div>

                <div style={{ display: 'grid', gridTemplateColumns: 'repeat(3, minmax(0, 1fr))', gap: 8 }}>
                  {QUALITY_OPTIONS.map((opt) => {
                    const active = settings.graphics.quality === opt.id;
                    return (
                      <button
                        key={opt.id}
                        onClick={() => {
                          playUiClick();
                          updateGraphics({ quality: opt.id });
                        }}
                        style={{
                          textAlign: 'left',
                          padding: '10px 11px',
                          borderRadius: 6,
                          background: active
                            ? 'rgba(200, 174, 116, 0.16)'
                            : 'rgba(15, 19, 24, 0.85)',
                          border: active
                            ? '1px solid rgba(200, 174, 116, 0.65)'
                            : '1px solid rgba(154, 165, 177, 0.18)',
                          display: 'flex',
                          flexDirection: 'column',
                          gap: 4,
                          transition: 'border-color 140ms ease, background-color 140ms ease',
                        }}
                      >
                        <div
                          style={{
                            display: 'flex',
                            alignItems: 'center',
                            justifyContent: 'space-between',
                            gap: 6,
                          }}
                        >
                          <span style={{ fontSize: 12.5, fontWeight: 700, color: '#ece7da' }}>
                            {opt.label}
                          </span>
                          <span
                            style={{
                              fontSize: 9.5,
                              fontWeight: 700,
                              textTransform: 'uppercase',
                              color: active ? '#e5d4a6' : '#7c8691',
                            }}
                          >
                            {opt.tag}
                          </span>
                        </div>
                        <span style={{ fontSize: 11, color: '#9ea8b3', lineHeight: 1.35 }}>
                          {opt.desc}
                        </span>
                      </button>
                    );
                  })}
                </div>
              </div>

              {/* DPR Resolution Selector */}
              <div
                className="panel-card"
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'space-between',
                  gap: 14,
                }}
              >
                <div style={{ flex: 1 }}>
                  <div style={{ fontSize: 13, fontWeight: 700, color: '#ece7da' }}>
                    Risoluzione DPR
                  </div>
                  <div style={{ fontSize: 11.5, color: '#9ea8b3', marginTop: 2 }}>
                    Limita la densità pixel a 1x per massimizzare gli FPS su monitor Retina/HiDPI.
                  </div>
                </div>
                <div className="segmented-control" style={{ minWidth: 230, flexShrink: 0 }}>
                  <button
                    className={`segment-btn ${settings.graphics.capDpr ? 'active' : ''}`}
                    onClick={() => {
                      playUiClick();
                      updateGraphics({ capDpr: true });
                    }}
                  >
                    1x Max FPS
                  </button>
                  <button
                    className={`segment-btn ${!settings.graphics.capDpr ? 'active' : ''}`}
                    onClick={() => {
                      playUiClick();
                      updateGraphics({ capDpr: false });
                    }}
                  >
                    Auto Retina
                  </button>
                </div>
              </div>

              {/* Reduced Map Animations Toggle */}
              <div
                className="panel-card"
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'space-between',
                  gap: 14,
                }}
              >
                <div>
                  <div style={{ fontSize: 13, fontWeight: 700, color: '#ece7da' }}>
                    Animazioni Mappa Ridotte
                  </div>
                  <div style={{ fontSize: 11.5, color: '#9ea8b3', marginTop: 2 }}>
                    Rende statiche le rotte diplomatiche e gli indicatori pulsanti per una visuale più stabile.
                  </div>
                </div>
                <button
                  className={`btn ${settings.graphics.reducedAnimations ? 'btn-primary' : 'btn-secondary'}`}
                  style={{ minWidth: 112 }}
                  onClick={() => {
                    playUiClick();
                    updateGraphics({ reducedAnimations: !settings.graphics.reducedAnimations });
                  }}
                >
                  {settings.graphics.reducedAnimations ? 'Attive' : 'Disattive'}
                </button>
              </div>

              {/* Show FPS Counter Toggle */}
              <div
                className="panel-card"
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'space-between',
                  gap: 14,
                }}
              >
                <div>
                  <div style={{ fontSize: 13, fontWeight: 700, color: '#ece7da' }}>
                    Mostra Contatore FPS
                  </div>
                  <div style={{ fontSize: 11.5, color: '#9ea8b3', marginTop: 2 }}>
                    Visualizza un indicatore live dei fotogrammi al secondo nell’angolo in alto.
                  </div>
                </div>
                <button
                  className={`btn ${settings.graphics.showFps ? 'btn-emerald' : 'btn-secondary'}`}
                  style={{ minWidth: 112 }}
                  onClick={() => {
                    playUiClick();
                    updateGraphics({ showFps: !settings.graphics.showFps });
                  }}
                >
                  {settings.graphics.showFps ? 'Visibile' : 'Nascosto'}
                </button>
              </div>
            </>
          )}

          {activeTab === 'controls' && (
            <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
              <div>
                <div className="section-title" style={{ marginBottom: 8 }}>
                  Navigazione Mappa & Globo
                </div>
                <div
                  className="controls-grid"
                  style={{
                    display: 'grid',
                    gridTemplateColumns: 'repeat(auto-fit, minmax(280px, 1fr))',
                    gap: 8,
                  }}
                >
                  {MAP_CONTROLS.map((ctrl) => (
                    <div
                      key={ctrl.action}
                      className="panel-card"
                      style={{
                        padding: '9px 12px',
                        display: 'flex',
                        flexDirection: 'column',
                        gap: 5,
                      }}
                    >
                      <div
                        style={{
                          display: 'flex',
                          alignItems: 'center',
                          justifyContent: 'space-between',
                          gap: 8,
                        }}
                      >
                        <span style={{ fontSize: 12.5, fontWeight: 700, color: '#ece7da' }}>
                          {ctrl.action}
                        </span>
                        <div style={{ display: 'flex', gap: 4, flexWrap: 'wrap', justifyContent: 'flex-end' }}>
                          {ctrl.keys.map((k) => (
                            <kbd key={k} style={kbdStyle}>
                              {k}
                            </kbd>
                          ))}
                        </div>
                      </div>
                      <div style={{ fontSize: 11, color: '#9ea8b3', lineHeight: 1.35 }}>
                        {ctrl.detail}
                      </div>
                    </div>
                  ))}
                </div>
              </div>

              <div>
                <div className="section-title" style={{ marginBottom: 8 }}>
                  Simulazione & Comandi Rapidi
                </div>
                <div
                  className="controls-grid"
                  style={{
                    display: 'grid',
                    gridTemplateColumns: 'repeat(auto-fit, minmax(280px, 1fr))',
                    gap: 8,
                  }}
                >
                  {SIM_CONTROLS.map((ctrl) => (
                    <div
                      key={ctrl.action}
                      className="panel-card"
                      style={{
                        padding: '9px 12px',
                        display: 'flex',
                        flexDirection: 'column',
                        gap: 5,
                      }}
                    >
                      <div
                        style={{
                          display: 'flex',
                          alignItems: 'center',
                          justifyContent: 'space-between',
                          gap: 8,
                        }}
                      >
                        <span style={{ fontSize: 12.5, fontWeight: 700, color: '#ece7da' }}>
                          {ctrl.action}
                        </span>
                        <div style={{ display: 'flex', gap: 4, flexWrap: 'wrap', justifyContent: 'flex-end' }}>
                          {ctrl.keys.map((k) => (
                            <kbd key={k} style={kbdStyle}>
                              {k}
                            </kbd>
                          ))}
                        </div>
                      </div>
                      <div style={{ fontSize: 11, color: '#9ea8b3', lineHeight: 1.35 }}>
                        {ctrl.detail}
                      </div>
                    </div>
                  ))}
                </div>
              </div>
            </div>
          )}
        </div>

        {/* Footer */}
        <div
          className="modal-footer"
          style={{
            justifyContent: 'space-between',
            background: 'rgba(13, 17, 22, 0.94)',
          }}
        >
          <button
            className="btn btn-ghost"
            onClick={() => {
              playUiClick();
              onResetDefaults();
            }}
          >
            <RotateCcw size={13} /> Ripristina Predefiniti
          </button>
          <button
            className="btn btn-primary"
            onClick={() => {
              playUiClick();
              onClose();
            }}
          >
            Chiudi
          </button>
        </div>
      </div>
    </div>
  );
};
