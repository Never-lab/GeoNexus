/// <reference types="vite/client" />

import { MinistryId, Politician } from '../engine/types';
import { COUNTRY_CATALOG } from './countryCatalog';

/**
 * Institutional Portrait Asset Registry & Cultural/Gender/Role Resolver
 *
 * Automatically discovers every bespoke and pool portrait image dropped into
 * `src/assets/portraits/*.{png,jpg,jpeg,webp}` and indexes it by filename
 * without extension (e.g. `it_premier`, `it_interior`, `it_energy`, `pool_f_1`,
 * `pool_m_1`, `cn_president`, `ru_president`, etc.).
 *
 * Guarantees 100% real HOI4 oil-painted portrait coverage across all ~173
 * nations and ~2,500+ politicians while keeping cabinet faces distinct,
 * gender-accurate, pin-free on foreign nations, and regionally coherent.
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

export type PortraitRegion = 'eu' | 'slav' | 'ea' | 'sa' | 'mena' | 'af' | 'lat';

export interface ResolvedPortrait {
  url: string | null;
  key: string | null;
  filterCss: string;
  mirror: boolean;
  isDirectMatch: boolean;
}

const DEFAULT_BESPOKE_FILTER = 'contrast(1.04) saturate(0.88)';

// Complete ISO-3166 alpha-2 -> PortraitRegion mapping covering all 174 catalog entries
const ISO2_TO_REGION: Record<string, PortraitRegion> = {
  // Western / Central / Northern / Southern Europe + Anglo / Oceania
  IT: 'eu', FR: 'eu', DE: 'eu', GB: 'eu', IE: 'eu', ES: 'eu', PT: 'eu',
  NL: 'eu', BE: 'eu', LU: 'eu', CH: 'eu', AT: 'eu', SE: 'eu', NO: 'eu',
  FI: 'eu', DK: 'eu', IS: 'eu', GL: 'eu', GR: 'eu', CY: 'eu',
  US: 'eu', CA: 'eu', AU: 'eu', NZ: 'eu', FK: 'eu', TF: 'eu', AQ: 'eu',

  // Slavic / Eastern Europe / Balkans / Baltics / Caucasus
  RU: 'slav', UA: 'slav', BY: 'slav', PL: 'slav', CZ: 'slav', SK: 'slav',
  HU: 'slav', RO: 'slav', BG: 'slav', RS: 'slav', HR: 'slav', SI: 'slav',
  BA: 'slav', ME: 'slav', MK: 'slav', AL: 'slav', MD: 'slav',
  EE: 'slav', LV: 'slav', LT: 'slav', GE: 'slav', AM: 'slav',

  // East & Southeast Asia + Pacific Islands
  CN: 'ea', JP: 'ea', KR: 'ea', KP: 'ea', TW: 'ea', MN: 'ea',
  VN: 'ea', TH: 'ea', KH: 'ea', LA: 'ea', MM: 'ea', MY: 'ea',
  ID: 'ea', BN: 'ea', PH: 'ea', TL: 'ea',
  PG: 'ea', FJ: 'ea', SB: 'ea', VU: 'ea', NC: 'ea',

  // South Asia
  IN: 'sa', PK: 'sa', BD: 'sa', LK: 'sa', NP: 'sa', BT: 'sa',

  // Middle East, North Africa, Turkey, Israel & Central Asia
  SA: 'mena', AE: 'mena', QA: 'mena', KW: 'mena', OM: 'mena', YE: 'mena',
  IQ: 'mena', IR: 'mena', SY: 'mena', JO: 'mena', LB: 'mena', PS: 'mena',
  IL: 'mena', TR: 'mena', EG: 'mena', LY: 'mena', TN: 'mena', DZ: 'mena',
  MA: 'mena', EH: 'mena', MR: 'mena', SD: 'mena', DJ: 'mena', AF: 'mena',
  KZ: 'mena', UZ: 'mena', TM: 'mena', KG: 'mena', TJ: 'mena', AZ: 'mena',

  // Sub-Saharan Africa & Afro-Caribbean
  NG: 'af', ZA: 'af', ET: 'af', KE: 'af', GH: 'af', SN: 'af', CI: 'af',
  CM: 'af', CD: 'af', CG: 'af', AO: 'af', MZ: 'af', TZ: 'af', UG: 'af',
  RW: 'af', BI: 'af', SO: 'af', ER: 'af', SS: 'af', TD: 'af', NE: 'af',
  ML: 'af', BF: 'af', GN: 'af', GW: 'af', SL: 'af', LR: 'af', GM: 'af',
  TG: 'af', BJ: 'af', GA: 'af', GQ: 'af', CF: 'af', NA: 'af', BW: 'af',
  ZW: 'af', ZM: 'af', MW: 'af', MG: 'af', LS: 'af', SZ: 'af',
  HT: 'af', JM: 'af', BS: 'af', TT: 'af', GY: 'af', SR: 'af', BZ: 'af',

  // Latin America (Hispanic & Lusophone Americas)
  BR: 'lat', MX: 'lat', AR: 'lat', CO: 'lat', CL: 'lat', PE: 'lat',
  VE: 'lat', EC: 'lat', BO: 'lat', PY: 'lat', UY: 'lat', CU: 'lat',
  DO: 'lat', PR: 'lat', GT: 'lat', HN: 'lat', SV: 'lat', NI: 'lat',
  CR: 'lat', PA: 'lat',
};

const MINISTRY_SLOT_INDEX: Record<MinistryId, number> = {
  head_of_government: 0,
  economy: 1,
  foreign: 2,
  interior: 3,
  energy: 4,
  health: 5,
  justice: 6,
  defense: 7,
  intelligence: 8,
};

// Known female first names across all 16 cultural pools for legacy/missing-gender safety
const KNOWN_FEMALE_FIRST_NAMES = new Set<string>([
  'chiara', 'elena', 'alessia', 'giulia', 'sofia', 'beatrice', 'valeria', 'federica',
  'silvia', 'marta', 'francesca', 'camilla', 'laura', 'veronica', 'ilaria', 'elisa',
  'claire', 'isabelle', 'camille', 'amelie', 'celine', 'margaux', 'delphine', 'nathalie',
  'pauline', 'sophie', 'valerie', 'helene', 'audrey', 'elodie',
  'katrin', 'sabine', 'hanna', 'anja', 'bettina', 'claudia', 'miriam', 'franziska',
  'birgit', 'kerstin', 'petra', 'susanne', 'anouk', 'sanne',
  'margaret', 'victoria', 'eleanor', 'fiona', 'hannah', 'catherine', 'abigail', 'caroline',
  'rachel', 'natalie', 'evelyn', 'rebecca', 'lauren',
  'lucia', 'beatriz', 'camila', 'mariana', 'carmen', 'natalia', 'isabel', 'daniela',
  'gabriela', 'adriana', 'paula', 'fernanda', 'ines', 'carolina', 'raquel', 'juliana',
  'helena', 'leticia', 'aline', 'renata',
  'iryna', 'agnieszka', 'katarzyna', 'olena', 'svetlana', 'yulia', 'monika', 'zuzana',
  'milena', 'daria', 'magdalena', 'ioana', 'maja',
  'astrid', 'freja', 'ingrid', 'linnea', 'signe', 'katri', 'sanna', 'sofie', 'nora',
  'ida', 'tuuli', 'emilia',
  'amira', 'layla', 'nadia', 'salma', 'rania', 'dina', 'yasmin', 'farah', 'huda',
  'lina', 'samira', 'mariam', 'nour', 'zeinab',
  'shirin', 'parisa', 'leila', 'maryam', 'amina', 'dinara', 'madina', 'soraya',
  'narges', 'aigul', 'zarina', 'anahita', 'roya', 'gulnara',
  'noa', 'tamar', 'maya', 'shira', 'michal', 'hila', 'adi', 'dana', 'roni', 'yael',
  'orly', 'lior', 'tal', 'ayelet',
  'selin', 'elif', 'zeynep', 'defne', 'aylin', 'derya', 'pinar', 'melis', 'asli',
  'esra', 'berna', 'nihan', 'gamze', 'ece',
  'mei-ling', 'fang', 'lin', 'jing', 'hui', 'soo-jin', 'ji-eun', 'linh', 'lan',
  'siti', 'putri', 'siriporn', 'grace',
  'haruka', 'yumi', 'aoi', 'keiko', 'mayumi', 'sakura', 'naomi', 'rina', 'ayaka',
  'chihiro', 'mika', 'eri', 'akiko', 'satomi',
  'ananya', 'priya', 'kavita', 'meera', 'neha', 'sunita', 'ayesha', 'fatima', 'zoya',
  'roshni', 'divya', 'shreya', 'sadia', 'nandini',
  'ngozi', 'zanele', 'wanjiku', 'fatou', 'aissatou', 'naledi', 'chidinma', 'esther',
  'selam', 'mireille', 'rudo',
]);

// Portraits that carry a national lapel flag pin and must never be mirrored
const PINNED_PORTRAIT_KEYS = new Set<string>([
  'it_premier',
  'it_economy',
  'it_foreign',
  'it_defense',
  'it_interior',
  'it_energy',
  'it_opposition',
  'us_president',
  'fr_president',
]);

// Curated non-colliding assignments for Italy's remaining two starting cabinet ministers
// so all 9 Italian cabinet ministers + opposition leader have 10 distinct non-repeating looks.
const CURATED_ID_OVERRIDES: Record<
  string,
  { key: string; filterCss: string; mirror: boolean }
> = {
  // Edoardo Galli (64, Venezia, senior magistrate) -> distinguished bespectacled senior statesman
  pol_380_justice: {
    key: 'de_chancellor',
    filterCss: 'contrast(1.05) brightness(0.99) saturate(0.90) sepia(0.04)',
    mirror: false,
  },
  // Giulia Ferraro (52, Padova, physician & health minister) -> pin-free mirrored cool-slate studio variant
  pol_380_health: {
    key: 'pool_f_3',
    filterCss: 'contrast(1.06) brightness(1.02) saturate(0.82) hue-rotate(-6deg)',
    mirror: true,
  },
};

function hashSeed(input: string): number {
  let h = 2166136261;
  for (let i = 0; i < input.length; i++) {
    h ^= input.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return h >>> 0;
}

function listAssetsWithPrefix(prefix: string): string[] {
  return Object.keys(PORTRAIT_ASSETS)
    .filter((k) => k.startsWith(prefix))
    .sort((a, b) => a.localeCompare(b, undefined, { numeric: true }));
}

function uniqueExistingKeys(keys: string[]): string[] {
  const out: string[] = [];
  const seen = new Set<string>();
  for (let i = 0; i < keys.length; i++) {
    const k = keys[i];
    if (!seen.has(k) && Boolean(PORTRAIT_ASSETS[k])) {
      seen.add(k);
      out.push(k);
    }
  }
  return out;
}

function inferIso2FromPoliticianId(id: string): string | undefined {
  const m = /^pol_(\d{3})_/.exec(id);
  if (!m) return undefined;
  return COUNTRY_CATALOG[m[1]]?.iso2;
}

function inferRegionFromSkinTone(skinTone?: string): PortraitRegion {
  if (!skinTone) return 'eu';
  const clean = skinTone.trim().replace(/^#/, '');
  if (clean.length !== 6) return 'eu';
  const r = parseInt(clean.slice(0, 2), 16);
  const g = parseInt(clean.slice(2, 4), 16);
  const b = parseInt(clean.slice(4, 6), 16);
  if (Number.isNaN(r) || Number.isNaN(g) || Number.isNaN(b)) return 'eu';
  const luma = 0.299 * r + 0.587 * g + 0.114 * b;
  if (luma < 115) return 'af';
  if (luma < 162) return 'sa';
  if (luma < 188) return 'mena';
  return 'eu';
}

export function resolveRegionForIso2(iso2?: string): PortraitRegion | null {
  if (!iso2) return null;
  const code = iso2.trim().toUpperCase();
  return ISO2_TO_REGION[code] ?? null;
}

function resolvePoliticianGender(politician: Politician): 'M' | 'F' {
  if (politician.gender === 'F') return 'F';
  if (politician.gender === 'M') return 'M';
  const first = (politician.firstName ?? '').trim().toLowerCase();
  if (KNOWN_FEMALE_FIRST_NAMES.has(first)) return 'F';
  return 'M';
}

function buildArchivalFilterCss(politicianId: string, region: PortraitRegion): string {
  const h = hashSeed(`${politicianId}:archival_tone`);
  const contrast = 1.01 + (h % 5) * 0.02; // 1.01 .. 1.09
  const baseBrightness =
    region === 'af' ? 0.90 : region === 'sa' ? 0.93 : region === 'mena' || region === 'lat' ? 0.95 : 0.97;
  const brightness = baseBrightness + (((h >> 4) % 4) * 0.02);
  const saturate = 0.84 + (((h >> 8) % 5) * 0.022); // 0.84 .. 0.93
  const baseSepia =
    region === 'af' || region === 'sa' ? 0.08 : region === 'mena' || region === 'lat' ? 0.05 : 0.01;
  const sepia = baseSepia + (((h >> 12) % 3) * 0.02);
  return `contrast(${contrast.toFixed(2)}) brightness(${brightness.toFixed(2)}) saturate(${saturate.toFixed(2)}) sepia(${sepia.toFixed(2)})`;
}

/**
 * Returns keys that belong to a country's own bespoke flagship characters
 * so procedural/other cabinet members in that same country don't duplicate
 * their own President, PM, Chancellor, or bespoke ministers.
 */
function getHomeExclusionSet(iso: string): Set<string> {
  switch (iso) {
    case 'IT':
      return new Set([
        'pool_f_1', // it_premier
        'pool_f_2', // it_energy
        'pool_m_1', // it_interior
        'pool_m_2', // it_economy
        'pool_m_3', // it_foreign
        'pool_m_4', // it_defense
        'it_intel', // pol_380_intelligence
      ]);
    case 'US':
      return new Set(['pool_m_6', 'us_president']);
    case 'FR':
      return new Set(['pool_m_5', 'fr_president']);
    case 'GB':
      return new Set(['uk_pm']);
    case 'DE':
      return new Set(['de_chancellor']);
    case 'RU':
      return new Set(['ru_president']);
    case 'CN':
      return new Set(['cn_president']);
    default:
      return new Set();
  }
}

/**
 * Builds culturally coherent, pin-free pools for each region and gender.
 * Automatically prioritizes any dedicated regional assets (`eu_m_*`, `ea_f_*`,
 * `af_m_*`, `sa_m_*`, `mena_m_*`, `lat_m_*`, `mil_f_*`, etc.) if present,
 * seamlessly backed by our 9 pin-free `pool_*` + 5 natively pin-free portraits.
 */
function buildRegionalPools(
  region: PortraitRegion,
  gender: 'M' | 'F',
  effectiveIso2?: string
): { primary: string[]; cabinet: string[]; military: string[] } {
  const iso = effectiveIso2?.toUpperCase() ?? '';
  const excluded = getHomeExclusionSet(iso);
  const keepAllowed = (keys: string[]) =>
    uniqueExistingKeys(keys).filter((k) => !excluded.has(k));

  const euM = listAssetsWithPrefix('eu_m_');
  const euF = listAssetsWithPrefix('eu_f_');
  const slavM = listAssetsWithPrefix('slav_m_');
  const slavF = listAssetsWithPrefix('slav_f_');
  const eaM = listAssetsWithPrefix('ea_m_');
  const eaF = listAssetsWithPrefix('ea_f_');
  const saM = listAssetsWithPrefix('sa_m_');
  const saF = listAssetsWithPrefix('sa_f_');
  const menaM = listAssetsWithPrefix('mena_m_');
  const menaF = listAssetsWithPrefix('mena_f_');
  const afM = listAssetsWithPrefix('af_m_');
  const afF = listAssetsWithPrefix('af_f_');
  const latM = listAssetsWithPrefix('lat_m_');
  const latF = listAssetsWithPrefix('lat_f_');
  const milM = listAssetsWithPrefix('mil_m_');
  const milF = listAssetsWithPrefix('mil_f_');

  // Pin-free female pool: pool_f_1 (dark bob), pool_f_2 (glasses updo), pool_f_3 (wavy chestnut)
  const pinFreeFemaleDarkFirst = ['pool_f_1', 'pool_f_3', 'pool_f_2'];
  const pinFreeFemaleEuro = ['pool_f_2', 'pool_f_1', 'pool_f_3'];

  // Pin-free male pools ordered for visual/regional harmony
  const pinFreeMaleWestern = [
    'pool_m_5', 'uk_pm', 'de_chancellor', 'pool_m_1', 'pool_m_2',
    'pool_m_3', 'pool_m_4', 'pool_m_6', 'ru_president',
  ];
  const pinFreeMaleSlavic = [
    'ru_president', 'de_chancellor', 'uk_pm', 'pool_m_3', 'pool_m_6',
    'pool_m_2', 'pool_m_1', 'pool_m_5', 'pool_m_4',
  ];
  const pinFreeMaleDarkWarm = [
    'pool_m_4', 'pool_m_1', 'pool_m_2', 'pool_m_5', 'uk_pm',
    'pool_m_3', 'de_chancellor', 'pool_m_6',
  ];
  const pinFreeMaleEastAsia = [
    'cn_president', 'pool_m_5', 'pool_m_2', 'uk_pm', 'pool_m_1',
    'de_chancellor', 'pool_m_3', 'pool_m_4',
  ];

  // Female military/defense ministers strictly use female military or female portraits (never male admiral)
  const military =
    gender === 'F'
      ? keepAllowed([...milF])
      : keepAllowed([...milM, 'it_intel']);

  if (gender === 'F') {
    switch (region) {
      case 'eu':
        return {
          primary: keepAllowed([...euF, ...pinFreeFemaleEuro]),
          cabinet: keepAllowed([...euF, ...slavF, ...pinFreeFemaleEuro, ...latF]),
          military,
        };
      case 'slav':
        return {
          primary: keepAllowed([...slavF, ...pinFreeFemaleEuro]),
          cabinet: keepAllowed([...slavF, ...euF, ...pinFreeFemaleEuro]),
          military,
        };
      case 'ea':
        return {
          primary: keepAllowed([...eaF, 'pool_f_1', 'pool_f_3']),
          cabinet: keepAllowed([...eaF, ...pinFreeFemaleDarkFirst]),
          military,
        };
      case 'sa':
        return {
          primary: keepAllowed([...saF, 'pool_f_1', 'pool_f_3']),
          cabinet: keepAllowed([...saF, ...menaF, ...pinFreeFemaleDarkFirst]),
          military,
        };
      case 'mena':
        return {
          primary: keepAllowed([...menaF, 'pool_f_1', 'pool_f_3']),
          cabinet: keepAllowed([...menaF, ...latF, ...saF, ...pinFreeFemaleDarkFirst]),
          military,
        };
      case 'af':
        return {
          primary: keepAllowed([...afF, 'pool_f_1', 'pool_f_3']),
          cabinet: keepAllowed([...afF, ...pinFreeFemaleDarkFirst]),
          military,
        };
      case 'lat':
        return {
          primary: keepAllowed([...latF, 'pool_f_3', 'pool_f_1']),
          cabinet: keepAllowed([...latF, ...menaF, ...pinFreeFemaleDarkFirst]),
          military,
        };
    }
  }

  // Male pools
  switch (region) {
    case 'eu':
      return {
        primary: keepAllowed([...euM, ...pinFreeMaleWestern]),
        cabinet: keepAllowed([...euM, ...pinFreeMaleWestern, ...slavM]),
        military,
      };
    case 'slav':
      return {
        primary: keepAllowed([...slavM, 'ru_president', 'de_chancellor', 'uk_pm']),
        cabinet: keepAllowed([...slavM, ...pinFreeMaleSlavic, ...euM]),
        military,
      };
    case 'ea':
      return {
        primary: keepAllowed([...eaM, 'cn_president']),
        cabinet: keepAllowed([...eaM, ...pinFreeMaleEastAsia]),
        military,
      };
    case 'sa':
      return {
        primary: keepAllowed([...saM, 'pool_m_4', 'pool_m_1', 'pool_m_2']),
        cabinet: keepAllowed([...saM, ...menaM, ...pinFreeMaleDarkWarm]),
        military,
      };
    case 'mena':
      return {
        primary: keepAllowed([...menaM, 'pool_m_4', 'pool_m_1', 'pool_m_2']),
        cabinet: keepAllowed([...menaM, ...latM, ...saM, ...pinFreeMaleDarkWarm]),
        military,
      };
    case 'af':
      return {
        primary: keepAllowed([...afM, 'pool_m_4', 'pool_m_1', 'pool_m_5']),
        cabinet: keepAllowed([...afM, ...pinFreeMaleDarkWarm]),
        military,
      };
    case 'lat':
      return {
        primary: keepAllowed([...latM, 'pool_m_1', 'pool_m_4', 'pool_m_5', 'pool_m_2']),
        cabinet: keepAllowed([...latM, ...menaM, ...pinFreeMaleDarkWarm]),
        military,
      };
  }
}

function buildEmergencyFallbackPool(gender: 'M' | 'F'): string[] {
  const allKeys = Object.keys(PORTRAIT_ASSETS).sort();
  const isFemaleKey = (k: string) =>
    k.includes('_f_') ||
    k === 'it_premier' ||
    k === 'it_opposition' ||
    k === 'it_energy' ||
    k === 'it_health';

  const matching = allKeys.filter((k) => (gender === 'F' ? isFemaleKey(k) : !isFemaleKey(k)));
  return matching.length > 0 ? matching : allKeys;
}

export function getPortraitImageUrl(portraitKey?: string): string | null {
  if (!portraitKey) return null;
  const normalized = portraitKey.trim();
  if (!normalized) return null;
  return PORTRAIT_ASSETS[normalized] ?? null;
}

/**
 * Resolves ANY politician across all 173+ nations to a real HOI4 oil-painted
 * portrait asset URL + subtle archival CSS filter + optional horizontal framing.
 *
 * Priority:
 *  1. Direct handcrafted `politician.portraitKey` match in `PORTRAIT_ASSETS`.
 *  2. Curated non-colliding ID assignment (e.g. Italy's Justice & Health ministers).
 *  3. Military/uniform role match (defense/intelligence) respecting gender strictly.
 *  4. Deterministic cultural region + gender + ministry-slot spread resolver
 *     so cabinets avoid repeating the same face across adjacent ministries.
 *  5. Guaranteed non-null fallback across available painted assets.
 */
export function resolvePoliticianPortraitUrl(
  politician: Politician,
  iso2?: string
): ResolvedPortrait {
  // 1. Direct bespoke portrait key match
  if (politician.portraitKey) {
    const directKey = politician.portraitKey.trim();
    const directUrl = PORTRAIT_ASSETS[directKey];
    if (directUrl) {
      return {
        url: directUrl,
        key: directKey,
        filterCss: DEFAULT_BESPOKE_FILTER,
        mirror: false,
        isDirectMatch: true,
      };
    }
  }

  // 2. Curated per-character assignment (guarantees zero overlap in Italy's full 9-minister cabinet)
  const curated = CURATED_ID_OVERRIDES[politician.id];
  if (curated && PORTRAIT_ASSETS[curated.key]) {
    return {
      url: PORTRAIT_ASSETS[curated.key],
      key: curated.key,
      filterCss: curated.filterCss,
      mirror: curated.mirror && !PINNED_PORTRAIT_KEYS.has(curated.key),
      isDirectMatch: false,
    };
  }

  const effectiveIso2 =
    (iso2 && iso2.trim().toUpperCase()) || inferIso2FromPoliticianId(politician.id);
  const region: PortraitRegion =
    resolveRegionForIso2(effectiveIso2) ?? inferRegionFromSkinTone(politician.portrait?.skinTone);
  const gender = resolvePoliticianGender(politician);
  const idHash = hashSeed(`${effectiveIso2 ?? ''}:${politician.id}`);
  const nationOffset = hashSeed(effectiveIso2 ?? politician.birthplace ?? politician.id);

  const { primary, cabinet, military } = buildRegionalPools(region, gender, effectiveIso2);

  // 3. Uniformed military / intelligence officers
  // With 1 uniform portrait, reserve it for Intelligence (avoiding duplicate uniforms on both Defense & Intelligence).
  // Once >=2 distinct military portraits exist, both Defense and Intelligence draw distinct uniform faces.
  const isUniformRole =
    military.length >= 2
      ? politician.ministryId === 'intelligence' ||
        politician.ministryId === 'defense' ||
        Boolean(politician.portrait?.uniform)
      : politician.ministryId === 'intelligence'
        ? Boolean(politician.portrait?.uniform) || idHash % 2 === 0
        : politician.ministryId === null && Boolean(politician.portrait?.uniform);

  if (isUniformRole && military.length > 0) {
    const slotShift = politician.ministryId === 'intelligence' ? 0 : 1;
    const milKey = military[(nationOffset + slotShift) % military.length];
    return {
      url: PORTRAIT_ASSETS[milKey],
      key: milKey,
      filterCss: buildArchivalFilterCss(politician.id, region),
      mirror: !PINNED_PORTRAIT_KEYS.has(milKey) && (idHash & 1) === 1,
      isDirectMatch: false,
    };
  }

  // 4. Regional + gender pool with clean cyclic slot stepping & wrap-around pose variation
  const activePrimary = primary.length > 0 ? primary : cabinet;
  const activeCabinet = cabinet.length > 0 ? cabinet : primary;

  if (activeCabinet.length > 0) {
    let chosenKey: string;
    let shouldMirror = false;

    const headKey =
      activePrimary.length > 0
        ? activePrimary[nationOffset % activePrimary.length]
        : activeCabinet[nationOffset % activeCabinet.length];

    if (politician.ministryId === 'head_of_government') {
      chosenKey = headKey;
      shouldMirror = false;
    } else if (politician.ministryId !== null) {
      const slot = MINISTRY_SLOT_INDEX[politician.ministryId] ?? 1;
      const len = activeCabinet.length;
      const headIdxInCabinet = activeCabinet.indexOf(headKey);
      const baseOffset = headIdxInCabinet >= 0 ? headIdxInCabinet : nationOffset % len;
      const idx = (baseOffset + slot) % len;
      const wrapCount = Math.floor(slot / len);
      chosenKey = activeCabinet[idx];
      // Alternate horizontal pose cleanly on each wrap pass so all 2*N face+pose variants are used before repeating
      shouldMirror = wrapCount % 2 === 1;
    } else {
      chosenKey = activeCabinet[(nationOffset + idHash) % activeCabinet.length];
      shouldMirror = (idHash & 1) === 1;
    }

    return {
      url: PORTRAIT_ASSETS[chosenKey],
      key: chosenKey,
      filterCss: buildArchivalFilterCss(politician.id, region),
      mirror: shouldMirror && !PINNED_PORTRAIT_KEYS.has(chosenKey),
      isDirectMatch: false,
    };
  }

  // 5. Guaranteed non-null fallback across available painted assets
  const emergency = buildEmergencyFallbackPool(gender);
  if (emergency.length > 0) {
    const fallbackKey = emergency[(nationOffset + idHash) % emergency.length];
    return {
      url: PORTRAIT_ASSETS[fallbackKey],
      key: fallbackKey,
      filterCss: buildArchivalFilterCss(politician.id, region),
      mirror: !PINNED_PORTRAIT_KEYS.has(fallbackKey) && (idHash & 1) === 1,
      isDirectMatch: false,
    };
  }

  return {
    url: null,
    key: null,
    filterCss: DEFAULT_BESPOKE_FILTER,
    mirror: false,
    isDirectMatch: false,
  };
}
