/// <reference types="vite/client" />

/**
 * Institutional Portrait Asset Registry
 *
 * Automatically discovers any bespoke portrait image dropped into
 * `src/assets/portraits/*.{png,jpg,jpeg,webp}` and indexes it by
 * filename without extension (e.g. `it_premier`, `us_president`).
 *
 * Safe when the directory is absent or empty.
 */

const rawPortraitModules = import.meta.glob(
  '../assets/portraits/*.{png,jpg,jpeg,webp}',
  { eager: true, import: 'default' }
) as Record<string, string>;

export const PORTRAIT_ASSETS: Record<string, string> = {};

for (const [assetPath, assetUrl] of Object.entries(rawPortraitModules)) {
  const fileName = assetPath.split(/[\\/]/).pop();
  if (!fileName || typeof assetUrl !== 'string') continue;
  const key = fileName.replace(/\.(png|jpe?g|webp)$/i, '').trim();
  if (key) {
    PORTRAIT_ASSETS[key] = assetUrl;
  }
}

export function getPortraitImageUrl(portraitKey?: string): string | null {
  if (!portraitKey) return null;
  const normalized = portraitKey.trim();
  if (!normalized) return null;
  return PORTRAIT_ASSETS[normalized] ?? null;
}
