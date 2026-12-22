export type GraphicsQuality = 'high' | 'balanced' | 'performance';
export type DisplayMode = 'fullscreen' | 'borderless' | 'windowed';

export interface GameSettings {
  audio: {
    muted: boolean;
    masterVolume: number;
    musicVolume: number;
    sfxVolume: number;
  };
  graphics: {
    displayMode: DisplayMode;
    quality: GraphicsQuality;
    capDpr: boolean;
    reducedAnimations: boolean;
    showFps: boolean;
  };
}

export const DEFAULT_SETTINGS: GameSettings = {
  audio: {
    muted: false,
    masterVolume: 0.7,
    musicVolume: 0.45,
    sfxVolume: 0.75,
  },
  graphics: {
    displayMode: 'fullscreen',
    quality: 'high',
    capDpr: false,
    reducedAnimations: false,
    showFps: false,
  },
};

const SETTINGS_STORAGE_KEY = 'geonexus2026_settings_v1';

function clamp01(value: unknown, fallback: number): number {
  if (typeof value !== 'number' || !Number.isFinite(value)) return fallback;
  return Math.max(0, Math.min(1, value));
}

function parseQuality(value: unknown, fallback: GraphicsQuality): GraphicsQuality {
  if (value === 'high' || value === 'balanced' || value === 'performance') {
    return value;
  }
  return fallback;
}

function parseDisplayMode(value: unknown, fallback: DisplayMode): DisplayMode {
  if (value === 'fullscreen' || value === 'borderless' || value === 'windowed') {
    return value;
  }
  return fallback;
}

function getStorage(): Storage | null {
  try {
    if (typeof window !== 'undefined' && window.localStorage) {
      return window.localStorage;
    }
  } catch {
    // Ignore storage access errors in restricted environments
  }
  return null;
}

export function loadGameSettings(): GameSettings {
  const storage = getStorage();
  if (!storage) {
    return {
      audio: { ...DEFAULT_SETTINGS.audio },
      graphics: { ...DEFAULT_SETTINGS.graphics },
    };
  }

  try {
    const raw = storage.getItem(SETTINGS_STORAGE_KEY);
    if (!raw) {
      return {
        audio: { ...DEFAULT_SETTINGS.audio },
        graphics: { ...DEFAULT_SETTINGS.graphics },
      };
    }

    const parsed = JSON.parse(raw) as Partial<GameSettings> | null;
    const rawAudio = parsed && typeof parsed.audio === 'object' ? parsed.audio : undefined;
    const rawGraphics = parsed && typeof parsed.graphics === 'object' ? parsed.graphics : undefined;

    return {
      audio: {
        muted:
          typeof rawAudio?.muted === 'boolean'
            ? rawAudio.muted
            : DEFAULT_SETTINGS.audio.muted,
        masterVolume: clamp01(rawAudio?.masterVolume, DEFAULT_SETTINGS.audio.masterVolume),
        musicVolume: clamp01(rawAudio?.musicVolume, DEFAULT_SETTINGS.audio.musicVolume),
        sfxVolume: clamp01(rawAudio?.sfxVolume, DEFAULT_SETTINGS.audio.sfxVolume),
      },
      graphics: {
        displayMode: parseDisplayMode(
          rawGraphics?.displayMode,
          DEFAULT_SETTINGS.graphics.displayMode
        ),
        quality: parseQuality(rawGraphics?.quality, DEFAULT_SETTINGS.graphics.quality),
        capDpr:
          typeof rawGraphics?.capDpr === 'boolean'
            ? rawGraphics.capDpr
            : DEFAULT_SETTINGS.graphics.capDpr,
        reducedAnimations:
          typeof rawGraphics?.reducedAnimations === 'boolean'
            ? rawGraphics.reducedAnimations
            : DEFAULT_SETTINGS.graphics.reducedAnimations,
        showFps:
          typeof rawGraphics?.showFps === 'boolean'
            ? rawGraphics.showFps
            : DEFAULT_SETTINGS.graphics.showFps,
      },
    };
  } catch {
    return {
      audio: { ...DEFAULT_SETTINGS.audio },
      graphics: { ...DEFAULT_SETTINGS.graphics },
    };
  }
}

export function saveGameSettings(settings: GameSettings): void {
  const storage = getStorage();
  if (!storage) return;

  const sanitized: GameSettings = {
    audio: {
      muted: Boolean(settings.audio.muted),
      masterVolume: clamp01(settings.audio.masterVolume, DEFAULT_SETTINGS.audio.masterVolume),
      musicVolume: clamp01(settings.audio.musicVolume, DEFAULT_SETTINGS.audio.musicVolume),
      sfxVolume: clamp01(settings.audio.sfxVolume, DEFAULT_SETTINGS.audio.sfxVolume),
    },
    graphics: {
      displayMode: parseDisplayMode(
        settings.graphics.displayMode,
        DEFAULT_SETTINGS.graphics.displayMode
      ),
      quality: parseQuality(settings.graphics.quality, DEFAULT_SETTINGS.graphics.quality),
      capDpr: Boolean(settings.graphics.capDpr),
      reducedAnimations: Boolean(settings.graphics.reducedAnimations),
      showFps: Boolean(settings.graphics.showFps),
    },
  };

  try {
    storage.setItem(SETTINGS_STORAGE_KEY, JSON.stringify(sanitized));
  } catch {
    // Ignore storage quota / restricted webview errors
  }
}
