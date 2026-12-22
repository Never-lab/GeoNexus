import { formatSimDate } from './constants';
import { DisplayMode } from './settings';
import { ensureWorldSystems } from './simulation';
import { SaveMeta, WorldState } from './types';

export type DesktopWindowAction = 'minimize' | 'toggleMaximize' | 'close';

export interface GeoNexusDesktopBridge {
  saveGame: (
    slot: string,
    data: WorldState,
    meta: SaveMeta['meta']
  ) => Promise<{ ok: boolean; slot?: string; filePath?: string; error?: string }>;
  loadGame: (
    slot: string
  ) => Promise<{
    ok: boolean;
    payload?: {
      version: string;
      slot: string;
      savedAt: string;
      meta: SaveMeta['meta'];
      data: WorldState;
    };
    error?: string;
  }>;
  listSaves: () => Promise<{ ok: boolean; saves: SaveMeta[]; error?: string }>;
  deleteSave: (slot: string) => Promise<{ ok: boolean; error?: string }>;
  getAppInfo: () => Promise<{
    version: string;
    isDesktop: boolean;
    savesDir: string;
    projectRoot: string;
  }>;
  setDisplayMode?: (mode: DisplayMode) => Promise<{ ok: boolean; mode: DisplayMode }>;
  getDisplayMode?: () => Promise<{ ok: boolean; mode: DisplayMode; isMaximized?: boolean }>;
  windowControl?: (
    action: DesktopWindowAction
  ) => Promise<{ ok: boolean; isMaximized?: boolean }>;
  quitApp?: () => Promise<{ ok: boolean }>;
}

declare global {
  interface Window {
    geoNexusDesktop?: GeoNexusDesktopBridge;
  }
}

interface StoredSavePayload {
  version: string;
  slot: string;
  savedAt: string;
  meta: SaveMeta['meta'];
  data: WorldState;
}

const LOCAL_STORAGE_PREFIX = 'geonexus2026_save_';

function sanitizeSlot(slot: string): string {
  return (
    String(slot || 'autosave')
      .replace(/[^a-zA-Z0-9_-]/g, '_')
      .slice(0, 64) || 'autosave'
  );
}

function buildSaveMeta(state: WorldState): SaveMeta['meta'] {
  const player = state.nations[state.playerNationIso];
  return {
    nationName: player?.name ?? state.playerNationIso,
    nationFlag: player?.flag ?? '🌍',
    dateStr: formatSimDate(state.day),
    gdpB: player ? Math.round(player.gdpB) : 0,
    role: state.playerRole,
  };
}

function getWebStorage(): Storage | null {
  try {
    if (typeof window !== 'undefined' && window.localStorage) {
      return window.localStorage;
    }
  } catch {
    // Ignore storage access errors in restricted webviews
  }
  return null;
}

export function isDesktopEnv(): boolean {
  return typeof window !== 'undefined' && Boolean(window.geoNexusDesktop);
}

export async function saveGameSlot(
  slot: string,
  state: WorldState
): Promise<{ ok: boolean; slot: string; error?: string }> {
  const safeSlot = sanitizeSlot(slot);
  const meta = buildSaveMeta(state);

  if (isDesktopEnv() && window.geoNexusDesktop) {
    try {
      const res = await window.geoNexusDesktop.saveGame(safeSlot, state, meta);
      return {
        ok: Boolean(res.ok),
        slot: res.slot ?? safeSlot,
        error: res.error,
      };
    } catch (err) {
      return {
        ok: false,
        slot: safeSlot,
        error: err instanceof Error ? err.message : String(err),
      };
    }
  }

  const storage = getWebStorage();
  if (!storage) {
    return {
      ok: false,
      slot: safeSlot,
      error: 'Archiviazione locale non disponibile in questo ambiente.',
    };
  }

  try {
    const payload: StoredSavePayload = {
      version: state.version || '1.0.0',
      slot: safeSlot,
      savedAt: new Date().toISOString(),
      meta,
      data: state,
    };
    storage.setItem(`${LOCAL_STORAGE_PREFIX}${safeSlot}`, JSON.stringify(payload));
    return { ok: true, slot: safeSlot };
  } catch (err) {
    return {
      ok: false,
      slot: safeSlot,
      error: err instanceof Error ? err.message : String(err),
    };
  }
}

export async function loadGameSlot(
  slot: string
): Promise<{ ok: boolean; state?: WorldState; meta?: SaveMeta; error?: string }> {
  const safeSlot = sanitizeSlot(slot);

  if (isDesktopEnv() && window.geoNexusDesktop) {
    try {
      const res = await window.geoNexusDesktop.loadGame(safeSlot);
      if (!res.ok || !res.payload?.data) {
        return { ok: false, error: res.error || 'Salvataggio non trovato.' };
      }
      return {
        ok: true,
        state: ensureWorldSystems(res.payload.data),
        meta: {
          slot: res.payload.slot || safeSlot,
          savedAt: res.payload.savedAt || '',
          meta: res.payload.meta || {},
        },
      };
    } catch (err) {
      return {
        ok: false,
        error: err instanceof Error ? err.message : String(err),
      };
    }
  }

  const storage = getWebStorage();
  if (!storage) {
    return { ok: false, error: 'Archiviazione locale non disponibile.' };
  }

  try {
    const raw = storage.getItem(`${LOCAL_STORAGE_PREFIX}${safeSlot}`);
    if (!raw) {
      return { ok: false, error: 'Salvataggio non trovato.' };
    }
    const parsed = JSON.parse(raw) as StoredSavePayload;
    if (!parsed || !parsed.data) {
      return { ok: false, error: 'File di salvataggio danneggiato.' };
    }
    return {
      ok: true,
      state: ensureWorldSystems(parsed.data),
      meta: {
        slot: parsed.slot || safeSlot,
        savedAt: parsed.savedAt || '',
        meta: parsed.meta || {},
      },
    };
  } catch (err) {
    return {
      ok: false,
      error: err instanceof Error ? err.message : String(err),
    };
  }
}

export async function listSaveSlots(): Promise<SaveMeta[]> {
  if (isDesktopEnv() && window.geoNexusDesktop) {
    try {
      const res = await window.geoNexusDesktop.listSaves();
      return res.ok && Array.isArray(res.saves) ? res.saves : [];
    } catch {
      return [];
    }
  }

  const storage = getWebStorage();
  if (!storage) return [];

  const saves: SaveMeta[] = [];
  for (let i = 0; i < storage.length; i++) {
    const key = storage.key(i);
    if (!key || !key.startsWith(LOCAL_STORAGE_PREFIX)) continue;
    try {
      const raw = storage.getItem(key);
      if (!raw) continue;
      const parsed = JSON.parse(raw) as Partial<StoredSavePayload>;
      saves.push({
        slot: parsed.slot || key.slice(LOCAL_STORAGE_PREFIX.length),
        savedAt: parsed.savedAt || '',
        meta: parsed.meta || {},
      });
    } catch {
      // Ignore malformed save entries
    }
  }

  saves.sort((a, b) => String(b.savedAt).localeCompare(String(a.savedAt)));
  return saves;
}

export async function deleteSaveSlot(
  slot: string
): Promise<{ ok: boolean; error?: string }> {
  const safeSlot = sanitizeSlot(slot);

  if (isDesktopEnv() && window.geoNexusDesktop) {
    try {
      const res = await window.geoNexusDesktop.deleteSave(safeSlot);
      return { ok: Boolean(res.ok), error: res.error };
    } catch (err) {
      return {
        ok: false,
        error: err instanceof Error ? err.message : String(err),
      };
    }
  }

  const storage = getWebStorage();
  if (!storage) {
    return { ok: false, error: 'Archiviazione locale non disponibile.' };
  }

  try {
    storage.removeItem(`${LOCAL_STORAGE_PREFIX}${safeSlot}`);
    return { ok: true };
  } catch (err) {
    return {
      ok: false,
      error: err instanceof Error ? err.message : String(err),
    };
  }
}

export async function applyDesktopDisplayMode(mode: DisplayMode): Promise<boolean> {
  if (isDesktopEnv() && window.geoNexusDesktop?.setDisplayMode) {
    try {
      const res = await window.geoNexusDesktop.setDisplayMode(mode);
      return Boolean(res?.ok ?? true);
    } catch {
      return false;
    }
  }

  // Graceful browser fallback for fullscreen toggle
  if (typeof document !== 'undefined') {
    try {
      if (mode === 'fullscreen' || mode === 'borderless') {
        if (!document.fullscreenElement && document.documentElement.requestFullscreen) {
          await document.documentElement.requestFullscreen();
        }
      } else if (document.fullscreenElement && document.exitFullscreen) {
        await document.exitFullscreen();
      }
      return true;
    } catch {
      return false;
    }
  }
  return false;
}

export async function sendDesktopWindowControl(
  action: DesktopWindowAction
): Promise<{ ok: boolean; isMaximized?: boolean }> {
  if (isDesktopEnv() && window.geoNexusDesktop?.windowControl) {
    try {
      return await window.geoNexusDesktop.windowControl(action);
    } catch {
      return { ok: false };
    }
  }
  return { ok: false };
}

export async function quitDesktopApp(): Promise<boolean> {
  if (isDesktopEnv() && window.geoNexusDesktop?.quitApp) {
    try {
      const res = await window.geoNexusDesktop.quitApp();
      return Boolean(res?.ok ?? true);
    } catch {
      return false;
    }
  }

  try {
    if (typeof window !== 'undefined') {
      window.close();
    }
  } catch {
    // Browser tabs opened manually generally ignore window.close()
  }
  return false;
}
