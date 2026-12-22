import React, { useEffect, useState } from 'react';
import { FolderOpen, Save, Trash2, X } from 'lucide-react';
import { SaveMeta, WorldState } from '../engine/types';
import { formatBillions } from '../engine/constants';
import { isDesktopEnv } from '../engine/storage';

interface SaveLoadModalProps {
  world: WorldState | null;
  saves: SaveMeta[];
  onRefreshSaves: () => void;
  onSave: (slot: string) => Promise<void>;
  onLoad: (slot: string) => Promise<void>;
  onDelete: (slot: string) => Promise<void>;
  onReturnToMenu?: () => void;
  onClose: () => void;
}

export const SaveLoadModal: React.FC<SaveLoadModalProps> = ({
  world,
  saves,
  onRefreshSaves,
  onSave,
  onLoad,
  onDelete,
  onReturnToMenu,
  onClose,
}) => {
  const [slotName, setSlotName] = useState('partita_1');
  const [busy, setBusy] = useState(false);
  const [savesLocation, setSavesLocation] = useState(isDesktopEnv() ? 'saves' : 'browser');

  useEffect(() => {
    onRefreshSaves();
  }, [onRefreshSaves]);

  useEffect(() => {
    if (!isDesktopEnv() || !window.geoNexusDesktop) return;
    window.geoNexusDesktop.getAppInfo().then((info) => {
      if (info.savesDir) setSavesLocation(info.savesDir);
    }).catch(() => {
      // Keep the relative saves label if the desktop bridge is unavailable.
    });
  }, []);

  const handleSave = async () => {
    if (!slotName.trim()) return;
    setBusy(true);
    try {
      await onSave(slotName.trim());
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="modal-backdrop">
      <div className="modal-panel" style={{ maxWidth: 520, width: '92%' }}>
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 14 }}>
          <h3 style={{ margin: 0, fontSize: 17, fontWeight: 700, color: '#f8fafc', overflowWrap: 'anywhere', paddingRight: 8 }}>
            Salvataggi Locali ({savesLocation})
          </h3>
          <button className="btn btn-ghost" style={{ padding: 4 }} onClick={onClose}>
            <X size={16} />
          </button>
        </div>

        {world && (
          <div style={{ display: 'flex', gap: 8, marginBottom: 16 }}>
            <input
              type="text"
              value={slotName}
              onChange={(e) => setSlotName(e.target.value)}
              placeholder="Nome salvataggio (es. italia_2028)"
              style={{
                flex: 1,
                padding: '8px 11px',
                borderRadius: 9,
                background: 'rgba(5, 9, 20, 0.8)',
                border: '1px solid var(--border-subtle)',
                color: '#f1f5f9',
                fontSize: 13,
              }}
            />
            <button className="btn btn-primary" disabled={busy} onClick={handleSave}>
              <Save size={14} /> Salva Ora
            </button>
          </div>
        )}

        <div style={{ fontSize: 11.5, fontWeight: 700, textTransform: 'uppercase', color: '#94a3b8', marginBottom: 8 }}>
          Partite Salvate ({saves.length})
        </div>

        <div style={{ display: 'flex', flexDirection: 'column', gap: 7, maxHeight: 280, overflowY: 'auto' }}>
          {saves.length === 0 ? (
            <div style={{ fontSize: 12.5, color: '#64748b', padding: '16px 8px', textAlign: 'center' }}>
              Nessun salvataggio locale presente.
            </div>
          ) : (
            saves.map((s) => (
              <div
                key={s.slot}
                style={{
                  display: 'flex',
                  justifyContent: 'space-between',
                  alignItems: 'center',
                  padding: '9px 11px',
                  borderRadius: 9,
                  background: 'rgba(15, 24, 44, 0.8)',
                  border: '1px solid rgba(148, 163, 184, 0.16)',
                }}
              >
                <div>
                  <div style={{ fontSize: 13, fontWeight: 700, color: '#f1f5f9' }}>
                    {s.meta.nationFlag ?? '🌍'} {s.slot} — {s.meta.nationName ?? 'Partita'}
                  </div>
                  <div className="num" style={{ fontSize: 11, color: '#94a3b8' }}>
                    {s.meta.dateStr ?? ''} · {s.meta.gdpB ? `PIL ${formatBillions(s.meta.gdpB)}` : ''} ·{' '}
                    {s.meta.role === 'opposition' ? 'Opposizione' : 'Governo'}
                  </div>
                </div>
                <div style={{ display: 'flex', gap: 6 }}>
                  <button
                    className="btn btn-primary"
                    style={{ padding: '5px 9px', fontSize: 11.5 }}
                    onClick={async () => {
                      await onLoad(s.slot);
                      onClose();
                    }}
                  >
                    <FolderOpen size={13} /> Carica
                  </button>
                  <button
                    className="btn btn-ghost"
                    style={{ padding: '5px 7px', color: '#fb7185' }}
                    onClick={() => onDelete(s.slot)}
                  >
                    <Trash2 size={13} />
                  </button>
                </div>
              </div>
            ))
          )}
        </div>

        {onReturnToMenu && (
          <div style={{ marginTop: 16, paddingTop: 12, borderTop: '1px solid rgba(148,163,184,0.16)', display: 'flex', justifyContent: 'space-between' }}>
            <button className="btn btn-danger" onClick={onReturnToMenu}>
              Torna al Menu Iniziale
            </button>
            <button className="btn btn-ghost" onClick={onClose}>
              Continua Partita
            </button>
          </div>
        )}
      </div>
    </div>
  );
};
