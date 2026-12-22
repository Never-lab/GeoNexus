import React, { useState } from 'react';
import {
  AlertTriangle,
  Home,
  Keyboard,
  Play,
  Power,
  Save,
  SlidersHorizontal,
} from 'lucide-react';
import { PlayerRole } from '../engine/types';
import { FlagBadge } from './FlagBadge';
import { playUiClick } from '../engine/audio';

export interface PauseMenuModalProps {
  nationName: string;
  nationIso2: string;
  dateStr: string;
  playerRole: PlayerRole;
  savesCount: number;
  onResume: () => void;
  onOpenSaveLoad: () => void;
  onOpenSettings: () => void;
  onOpenControls: () => void;
  onReturnToMainMenu: () => void;
  onQuitGame: () => void;
}

export const PauseMenuModal: React.FC<PauseMenuModalProps> = ({
  nationName,
  nationIso2,
  dateStr,
  playerRole,
  savesCount,
  onResume,
  onOpenSaveLoad,
  onOpenSettings,
  onOpenControls,
  onReturnToMainMenu,
  onQuitGame,
}) => {
  const [confirmAction, setConfirmAction] = useState<'none' | 'main_menu' | 'quit'>('none');

  return (
    <div
      className="modal-backdrop"
      style={{ zIndex: 76 }}
      onClick={(e) => {
        if (e.target === e.currentTarget && confirmAction === 'none') {
          onResume();
        }
      }}
    >
      <div
        className="modal-dialog pause-menu-dialog"
        role="dialog"
        aria-modal="true"
        aria-label="Menu di Pausa"
        style={{
          width: 'min(430px, calc(100vw - 32px))',
          background: 'rgba(18, 23, 29, 0.98)',
          border: '1px solid rgba(200, 174, 116, 0.48)',
        }}
      >
        {/* Top War-Room Header */}
        <div
          style={{
            padding: '18px 20px 14px',
            borderBottom: '1px solid rgba(200, 174, 116, 0.22)',
            background:
              'linear-gradient(180deg, rgba(200, 174, 116, 0.12) 0%, rgba(18, 23, 29, 0.05) 100%)',
          }}
        >
          <div
            style={{
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'space-between',
              gap: 8,
              marginBottom: 8,
            }}
          >
            <span
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                gap: 6,
                fontSize: 10,
                fontWeight: 800,
                letterSpacing: '0.13em',
                textTransform: 'uppercase',
                color: '#c8ae74',
              }}
            >
              <span className="status-dot amber" />
              Simulazione in Pausa
            </span>
            <span className="badge badge-cyan num" style={{ fontSize: 10.5 }}>
              {dateStr}
            </span>
          </div>

          <h2
            style={{
              margin: '0 0 10px',
              fontSize: 22,
              fontWeight: 800,
              fontFamily: 'Georgia, "Palatino Linotype", serif',
              color: '#ece7da',
              letterSpacing: '0.02em',
            }}
          >
            Menu di Pausa
          </h2>

          <div
            style={{
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'space-between',
              padding: '8px 10px',
              borderRadius: 6,
              background: 'rgba(13, 17, 22, 0.84)',
              border: '1px solid rgba(154, 165, 177, 0.16)',
            }}
          >
            <div style={{ display: 'flex', alignItems: 'center', gap: 9, minWidth: 0 }}>
              <FlagBadge iso2={nationIso2} size={20} />
              <span
                style={{
                  fontSize: 13,
                  fontWeight: 700,
                  color: '#ece7da',
                  overflow: 'hidden',
                  textOverflow: 'ellipsis',
                  whiteSpace: 'nowrap',
                }}
              >
                {nationName}
              </span>
            </div>
            <span
              className={`badge ${playerRole === 'government' ? 'badge-emerald' : 'badge-amber'}`}
              style={{ fontSize: 10, textTransform: 'uppercase' }}
            >
              {playerRole === 'government' ? 'Governo' : 'Opposizione'}
            </span>
          </div>
        </div>

        {/* Command Actions */}
        <div
          style={{
            padding: '16px 20px 18px',
            display: 'flex',
            flexDirection: 'column',
            gap: 8,
          }}
        >
          <button
            className="btn btn-primary btn-block"
            style={{
              justifyContent: 'space-between',
              padding: '12px 15px',
              fontSize: 13.5,
              fontWeight: 700,
            }}
            onClick={onResume}
          >
            <span style={{ display: 'inline-flex', alignItems: 'center', gap: 9 }}>
              <Play size={15} /> Riprendi Partita
            </span>
            <span
              className="mono"
              style={{
                fontSize: 10,
                padding: '2px 6px',
                borderRadius: 4,
                background: 'rgba(12, 16, 12, 0.35)',
                border: '1px solid rgba(235, 228, 210, 0.28)',
                color: '#f3eee0',
              }}
            >
              ESC
            </span>
          </button>

          <button
            className="btn btn-secondary btn-block"
            style={{ justifyContent: 'space-between', padding: '11px 14px', fontSize: 13 }}
            onClick={() => {
              playUiClick();
              setConfirmAction('none');
              onOpenSaveLoad();
            }}
          >
            <span style={{ display: 'inline-flex', alignItems: 'center', gap: 9, color: '#ece7da' }}>
              <Save size={15} color="#c8ae74" /> Salva / Carica Partita
            </span>
            <span style={{ fontSize: 11, color: '#9ea8b3' }}>
              {savesCount > 0 ? `${savesCount} slot` : 'Nuovo slot'}
            </span>
          </button>

          <button
            className="btn btn-secondary btn-block"
            style={{ justifyContent: 'space-between', padding: '11px 14px', fontSize: 13 }}
            onClick={() => {
              playUiClick();
              setConfirmAction('none');
              onOpenSettings();
            }}
          >
            <span style={{ display: 'inline-flex', alignItems: 'center', gap: 9, color: '#ece7da' }}>
              <SlidersHorizontal size={15} color="#c8ae74" /> Impostazioni
            </span>
            <span style={{ fontSize: 11, color: '#9ea8b3' }}>Audio & Grafica</span>
          </button>

          <button
            className="btn btn-secondary btn-block"
            style={{ justifyContent: 'space-between', padding: '11px 14px', fontSize: 13 }}
            onClick={() => {
              playUiClick();
              setConfirmAction('none');
              onOpenControls();
            }}
          >
            <span style={{ display: 'inline-flex', alignItems: 'center', gap: 9, color: '#ece7da' }}>
              <Keyboard size={15} color="#c8ae74" /> Comandi
            </span>
            <span style={{ fontSize: 11, color: '#9ea8b3' }}>Tasti & Mappa</span>
          </button>

          <div className="divider" style={{ margin: '6px 0' }} />

          {/* Return to Main Menu (with inline confirmation) */}
          {confirmAction === 'main_menu' ? (
            <div
              style={{
                padding: '10px 12px',
                borderRadius: 6,
                background: 'rgba(201, 157, 80, 0.12)',
                border: '1px solid rgba(201, 157, 80, 0.45)',
                display: 'flex',
                flexDirection: 'column',
                gap: 8,
              }}
            >
              <div style={{ display: 'flex', alignItems: 'center', gap: 7, fontSize: 12, color: '#ece7da', fontWeight: 600 }}>
                <AlertTriangle size={14} color="#c99d50" />
                Tornare al Menu Iniziale? I progressi non salvati andranno persi.
              </div>
              <div style={{ display: 'flex', gap: 8 }}>
                <button
                  className="btn btn-amber"
                  style={{ flex: 1 }}
                  onClick={() => {
                    playUiClick();
                    onReturnToMainMenu();
                  }}
                >
                  Conferma Ritorno
                </button>
                <button
                  className="btn btn-ghost"
                  onClick={() => {
                    playUiClick();
                    setConfirmAction('none');
                  }}
                >
                  Annulla
                </button>
              </div>
            </div>
          ) : (
            <button
              className="btn btn-secondary btn-block"
              style={{ justifyContent: 'flex-start', padding: '10px 14px', fontSize: 13 }}
              onClick={() => {
                playUiClick();
                setConfirmAction('main_menu');
              }}
            >
              <Home size={15} color="#c99d50" /> Torna al Menu Iniziale
            </button>
          )}

          {/* Quit Game (with inline confirmation) */}
          {confirmAction === 'quit' ? (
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
                Uscire da GeoNexus 2026? I progressi non salvati andranno persi.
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
                    setConfirmAction('none');
                  }}
                >
                  Annulla
                </button>
              </div>
            </div>
          ) : (
            <button
              className="btn btn-danger btn-block"
              style={{ justifyContent: 'flex-start', padding: '10px 14px', fontSize: 13 }}
              onClick={() => {
                playUiClick();
                setConfirmAction('quit');
              }}
            >
              <Power size={15} /> Esci dal Gioco
            </button>
          )}
        </div>
      </div>
    </div>
  );
};
