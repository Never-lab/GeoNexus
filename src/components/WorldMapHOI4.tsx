import React, { useEffect, useMemo, useRef } from 'react';
import { MapMode, Nation, WarRecord } from '../engine/types';
import { PLANT_BLUEPRINTS } from '../engine/constants';
import { GeoCountryFeature, loadDetailedMapGeography } from '../data/geoLoader';
import { loadMapProvinces } from '../data/provinceLoader';
import { HOI4_MAP_COLORS, resolveHoi4NationTint } from '../data/hoi4Palette';

export type MapGraphicsQuality = 'high' | 'balanced' | 'performance';

export interface MapGraphicsSettings {
  quality: MapGraphicsQuality;
  capDpr: boolean;
  reducedAnimations: boolean;
  showFps: boolean;
}

const DEFAULT_MAP_GRAPHICS: MapGraphicsSettings = {
  quality: 'high',
  capDpr: false,
  reducedAnimations: false,
  showFps: false,
};

function computeMapDpr(gfx: MapGraphicsSettings): number {
  const nativeDpr = window.devicePixelRatio || 1;
  if (gfx.capDpr || gfx.quality === 'performance') {
    return 1;
  }
  if (gfx.quality === 'balanced') {
    return Math.min(nativeDpr, 1.25);
  }
  return Math.min(nativeDpr, 2);
}

// Compact map-friendly names for long official labels (hoisted out of render loop)
const SHORT_MAP_LABELS: Record<string, string> = {
  '203': 'REP. CECA',
  '784': 'EMIRATI',
  '070': 'BOSNIA',
  '807': 'MACEDONIA',
  '140': 'CENTRAFRICA',
  '732': 'SAHARA OCC.',
  '214': 'REP. DOMINICANA',
  '180': 'RD CONGO',
  '178': 'CONGO',
  '728': 'SUD SUDAN',
  '598': 'PAPUA N.G.',
  '554': 'N. ZELANDA',
};

const DASH_TRADE: number[] = [5, 6];
const DASH_ENERGY: number[] = [7, 5];
const DASH_WAR: number[] = [6, 4];
const DASH_EMPTY: number[] = [];

export interface WorldMapHOI4Props {
  nations: Record<string, Nation>;
  playerNationIso: string;
  selectedNationIso: string | null;
  mapMode: MapMode;
  activeWars: WarRecord[];
  focusTarget: { lat: number; lon: number; nonce: number } | null;
  inMenu?: boolean;
  graphicsSettings?: MapGraphicsSettings;
  onFpsUpdate?: (fps: number) => void;
  onSelectNation: (isoNum: string) => void;
  onHoverNation?: (
    isoNum: string | null,
    screenPos?: { x: number; y: number },
    provinceName?: string | null
  ) => void;
}

const DEG2RAD = Math.PI / 180;
const LAT_MAX = 78;
const LAT_MIN = -58;

// Miller Cylindrical projection (classic Hearts of Iron IV strategic proportions)
function millerRawY(latDeg: number): number {
  const clamped = Math.max(-84, Math.min(84, latDeg));
  return 1.25 * Math.log(Math.tan(Math.PI / 4 + 0.4 * clamped * DEG2RAD));
}

const MILLER_Y_MAX = millerRawY(LAT_MAX);
const MILLER_Y_MIN = millerRawY(LAT_MIN);
const MILLER_Y_SPAN = MILLER_Y_MAX - MILLER_Y_MIN;

// Offscreen map resolution: conformal-like 2.12:1 aspect matching Miller [-58°, +78°]
const MAP_W = 4096;
const MAP_H = Math.round((MAP_W * MILLER_Y_SPAN) / (2 * Math.PI)); // ~1930

function lonToMapX(lon: number): number {
  return ((lon + 180) / 360) * MAP_W;
}

function latToMapY(lat: number): number {
  const clamped = Math.max(LAT_MIN - 4, Math.min(LAT_MAX + 4, lat));
  const raw = millerRawY(clamped);
  return ((MILLER_Y_MAX - raw) / MILLER_Y_SPAN) * MAP_H;
}

function mapYToLat(y: number): number {
  const v = Math.max(0, Math.min(1, y / MAP_H));
  const raw = MILLER_Y_MAX - v * MILLER_Y_SPAN;
  return (2.5 * Math.atan(Math.exp(0.8 * raw)) - 0.625 * Math.PI) / DEG2RAD;
}

function mapXToLon(x: number): number {
  const u = ((x / MAP_W) % 1 + 1) % 1;
  return u * 360 - 180;
}

function unwrapRingLon(ring: number[][], refLon?: number): Array<[number, number]> {
  let len = ring.length;
  if (
    len > 3 &&
    Math.abs(ring[0][0] - ring[len - 1][0]) < 1e-7 &&
    Math.abs(ring[0][1] - ring[len - 1][1]) < 1e-7
  ) {
    len -= 1;
  }
  if (len < 3) return [];

  let firstLon = ring[0][0];
  if (refLon !== undefined) {
    while (firstLon - refLon > 180) firstLon -= 360;
    while (firstLon - refLon < -180) firstLon += 360;
  }

  const out: Array<[number, number]> = [[firstLon, ring[0][1]]];
  let prevLon = firstLon;
  for (let i = 1; i < len; i++) {
    let lon = ring[i][0];
    while (lon - prevLon > 180) lon -= 360;
    while (lon - prevLon < -180) lon += 360;
    out.push([lon, ring[i][1]]);
    prevLon = lon;
  }
  return out;
}

interface HitPolygon {
  outer: Array<[number, number]>; // unwrapped [lon, lat]
  holes: Array<Array<[number, number]>>;
  minLon: number;
  maxLon: number;
  minLat: number;
  maxLat: number;
}

interface PreparedCountry {
  isoNum: string;
  englishName: string;
  path: Path2D;
  minX: number;
  maxX: number;
  minY: number;
  maxY: number;
  wrapShifts: number[]; // shifts in MAP_W units needed (e.g. [0] or [0, -MAP_W])
  hitPolygons: HitPolygon[];
  labelX: number;
  labelY: number;
  labelSpanX: number;
  areaWeight: number;
}

function pointInRing(lon: number, lat: number, ring: Array<[number, number]>): boolean {
  let inside = false;
  for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
    const xi = ring[i][0];
    const yi = ring[i][1];
    const xj = ring[j][0];
    const yj = ring[j][1];
    const intersect =
      yi > lat !== yj > lat && lon < ((xj - xi) * (lat - yi)) / (yj - yi + 1e-12) + xi;
    if (intersect) inside = !inside;
  }
  return inside;
}

function pointInHitPolygonAtLon(testLon: number, lat: number, poly: HitPolygon): boolean {
  if (testLon < poly.minLon || testLon > poly.maxLon) return false;
  if (!pointInRing(testLon, lat, poly.outer)) return false;

  for (let h = 0; h < poly.holes.length; h++) {
    if (pointInRing(testLon, lat, poly.holes[h])) {
      return false;
    }
  }
  return true;
}

function pointInPreparedCountry(lon: number, lat: number, c: PreparedCountry): boolean {
  for (let p = 0; p < c.hitPolygons.length; p++) {
    const poly = c.hitPolygons[p];
    if (lat < poly.minLat || lat > poly.maxLat) continue;

    // Test candidate wrapped longitudes without per-call array allocation
    if (
      pointInHitPolygonAtLon(lon, lat, poly) ||
      pointInHitPolygonAtLon(lon + 360, lat, poly) ||
      pointInHitPolygonAtLon(lon - 360, lat, poly)
    ) {
      return true;
    }
  }
  return false;
}

// ============================================================================
// DETERMINISTIC PROCEDURAL TERRAIN & HILLSHADE GENERATOR (HOI4 RELIEF)
// ============================================================================

function hash2i(ix: number, iy: number): number {
  let n = Math.imul(ix, 374761393) + Math.imul(iy, 668265263);
  n = (n ^ (n >>> 13)) >>> 0;
  n = Math.imul(n, 1274126177) >>> 0;
  return ((n ^ (n >>> 16)) >>> 0) / 4294967295;
}

function smoothstep(t: number): number {
  return t * t * (3 - 2 * t);
}

/** Seamless horizontal-wrapping value noise */
function valueNoiseWrap(x: number, y: number, periodX: number): number {
  const x0 = Math.floor(x);
  const y0 = Math.floor(y);
  const fx = smoothstep(x - x0);
  const fy = smoothstep(y - y0);

  const ix0 = ((x0 % periodX) + periodX) % periodX;
  const ix1 = (ix0 + 1) % periodX;

  const v00 = hash2i(ix0, y0);
  const v10 = hash2i(ix1, y0);
  const v01 = hash2i(ix0, y0 + 1);
  const v11 = hash2i(ix1, y0 + 1);

  const top = v00 + (v10 - v00) * fx;
  const bot = v01 + (v11 - v01) * fx;
  return top + (bot - top) * fy;
}

function fbmWrap(u: number, v: number, baseFreqX: number, baseFreqY: number, octaves: number): number {
  let sum = 0;
  let amp = 0.5;
  let norm = 0;
  let fx = baseFreqX;
  let fy = baseFreqY;
  for (let o = 0; o < octaves; o++) {
    sum += valueNoiseWrap(u * fx, v * fy, fx) * amp;
    norm += amp;
    amp *= 0.5;
    fx *= 2;
    fy *= 2;
  }
  return sum / norm;
}

function ridgedWrap(u: number, v: number, baseFreqX: number, baseFreqY: number): number {
  let sum = 0;
  let amp = 0.55;
  let norm = 0;
  let fx = baseFreqX;
  let fy = baseFreqY;
  for (let o = 0; o < 3; o++) {
    const n = valueNoiseWrap(u * fx, v * fy, fx);
    const r = 1 - Math.abs(n * 2 - 1);
    sum += r * r * amp;
    norm += amp;
    amp *= 0.48;
    fx *= 2;
    fy *= 2;
  }
  return sum / norm;
}

interface MountainBelt {
  lat: number;
  lon: number;
  rLat: number;
  rLon: number;
  angleDeg: number;
  height: number;
}

// Major real-world mountain belts & plateaus for realistic HOI4 hillshade topography
const MOUNTAIN_BELTS: MountainBelt[] = [
  // Europe
  { lat: 46.3, lon: 10.5, rLat: 1.8, rLon: 5.5, angleDeg: 14, height: 0.95 }, // Alps
  { lat: 42.7, lon: 0.7, rLat: 1.0, rLon: 3.0, angleDeg: -10, height: 0.72 }, // Pyrenees
  { lat: 42.3, lon: 13.4, rLat: 3.2, rLon: 1.2, angleDeg: -32, height: 0.56 }, // Apennines
  { lat: 47.4, lon: 23.2, rLat: 2.8, rLon: 4.5, angleDeg: -22, height: 0.62 }, // Carpathians
  { lat: 43.2, lon: 19.8, rLat: 2.4, rLon: 3.6, angleDeg: -28, height: 0.58 }, // Dinaric & Balkans
  { lat: 64.5, lon: 13.5, rLat: 6.5, rLon: 2.8, angleDeg: 28, height: 0.65 }, // Scandinavian Mts
  { lat: 42.5, lon: 44.5, rLat: 1.6, rLon: 5.2, angleDeg: -18, height: 0.92 }, // Caucasus
  { lat: 59.5, lon: 59.8, rLat: 8.5, rLon: 1.8, angleDeg: 5, height: 0.52 }, // Urals
  // Middle East & Asia
  { lat: 38.6, lon: 35.5, rLat: 2.5, rLon: 7.5, angleDeg: -6, height: 0.66 }, // Anatolian / Taurus
  { lat: 33.2, lon: 49.5, rLat: 4.5, rLon: 4.2, angleDeg: -38, height: 0.72 }, // Zagros
  { lat: 35.2, lon: 71.0, rLat: 3.2, rLon: 7.0, angleDeg: 16, height: 1.0 }, // Hindu Kush & Pamir
  { lat: 30.8, lon: 84.5, rLat: 4.2, rLon: 13.0, angleDeg: -16, height: 1.2 }, // Himalayas & Tibet
  { lat: 34.5, lon: 91.0, rLat: 4.8, rLon: 12.5, angleDeg: -4, height: 0.92 }, // Tibetan Plateau
  { lat: 42.2, lon: 82.0, rLat: 2.2, rLon: 10.5, angleDeg: 8, height: 0.85 }, // Tian Shan
  { lat: 49.0, lon: 89.0, rLat: 3.2, rLon: 8.5, angleDeg: -24, height: 0.74 }, // Altai
  { lat: 56.0, lon: 118.0, rLat: 5.0, rLon: 16.0, angleDeg: 14, height: 0.55 }, // East Siberian Highlands
  { lat: 36.6, lon: 138.2, rLat: 2.6, rLon: 1.4, angleDeg: 24, height: 0.66 }, // Japanese Alps
  // Africa
  { lat: 33.5, lon: -1.5, rLat: 1.9, rLon: 8.2, angleDeg: 18, height: 0.68 }, // Atlas Mts
  { lat: 9.2, lon: 38.8, rLat: 4.5, rLon: 3.5, angleDeg: 12, height: 0.76 }, // Ethiopian Highlands
  { lat: -4.0, lon: 34.5, rLat: 7.5, rLon: 3.2, angleDeg: 8, height: 0.58 }, // East African Rift
  { lat: -29.0, lon: 28.0, rLat: 3.2, rLon: 3.5, angleDeg: 25, height: 0.55 }, // Drakensberg
  // Americas
  { lat: 53.0, lon: -122.0, rLat: 10.5, rLon: 4.8, angleDeg: -34, height: 0.88 }, // Canadian Rockies
  { lat: 40.5, lon: -110.5, rLat: 8.2, rLon: 5.5, angleDeg: -16, height: 0.86 }, // US Rockies & Sierra
  { lat: 22.5, lon: -102.5, rLat: 6.5, rLon: 3.2, angleDeg: -30, height: 0.66 }, // Sierra Madre
  { lat: 38.8, lon: -78.5, rLat: 5.5, rLon: 2.4, angleDeg: 32, height: 0.44 }, // Appalachians
  { lat: -1.0, lon: -77.5, rLat: 8.5, rLon: 2.4, angleDeg: 12, height: 0.96 }, // Northern Andes
  { lat: -19.0, lon: -68.5, rLat: 10.5, rLon: 3.2, angleDeg: -12, height: 1.08 }, // Central Andes / Altiplano
  { lat: -38.5, lon: -70.8, rLat: 12.0, rLon: 2.0, angleDeg: -4, height: 0.92 }, // Southern Andes
  // Oceania
  { lat: -28.0, lon: 149.0, rLat: 9.5, rLon: 2.4, angleDeg: 14, height: 0.48 }, // Great Dividing Range
  { lat: -43.2, lon: 170.5, rLat: 3.2, rLon: 1.4, angleDeg: 34, height: 0.72 }, // Southern Alps NZ
];

interface BiomePatch {
  lat: number;
  lon: number;
  rLat: number;
  rLon: number;
  kind: 'desert' | 'forest' | 'tundra';
  strength: number;
}

const BIOME_PATCHES: BiomePatch[] = [
  // Arid / Desert belts
  { lat: 23.5, lon: 13.0, rLat: 8.5, rLon: 24.0, kind: 'desert', strength: 1.0 }, // Sahara
  { lat: 24.0, lon: 46.0, rLat: 7.5, rLon: 10.5, kind: 'desert', strength: 0.95 }, // Arabia
  { lat: 32.0, lon: 58.0, rLat: 6.5, rLon: 9.5, kind: 'desert', strength: 0.72 }, // Iran / Karakum
  { lat: 42.0, lon: 64.0, rLat: 6.0, rLon: 11.0, kind: 'desert', strength: 0.65 }, // Central Asia
  { lat: 41.5, lon: 96.0, rLat: 5.5, rLon: 14.0, kind: 'desert', strength: 0.78 }, // Gobi / Taklamakan
  { lat: -24.5, lon: 132.0, rLat: 7.5, rLon: 14.5, kind: 'desert', strength: 0.88 }, // Outback
  { lat: 31.5, lon: -110.0, rLat: 6.5, rLon: 8.0, kind: 'desert', strength: 0.72 }, // SW US / Sonora
  { lat: -23.0, lon: 17.5, rLat: 5.5, rLon: 5.0, kind: 'desert', strength: 0.7 }, // Namib / Kalahari
  // Lush / Boreal Forests
  { lat: -4.0, lon: -61.0, rLat: 9.5, rLon: 14.0, kind: 'forest', strength: 0.92 }, // Amazon
  { lat: 0.0, lon: 21.0, rLat: 6.5, rLon: 9.0, kind: 'forest', strength: 0.88 }, // Congo
  { lat: 59.0, lon: 92.0, rLat: 8.5, rLon: 48.0, kind: 'forest', strength: 0.78 }, // Siberian Taiga
  { lat: 55.5, lon: -102.0, rLat: 7.5, rLon: 26.0, kind: 'forest', strength: 0.76 }, // Canadian Boreal
  { lat: 52.0, lon: 14.0, rLat: 8.0, rLon: 16.0, kind: 'forest', strength: 0.62 }, // Central/Northern Europe
  { lat: 4.0, lon: 108.0, rLat: 11.0, rLon: 16.0, kind: 'forest', strength: 0.82 }, // SE Asia
  // High Arctic / Ice
  { lat: 73.0, lon: -42.0, rLat: 10.5, rLon: 22.0, kind: 'tundra', strength: 1.0 }, // Greenland
];

interface TerrainTextures {
  oceanCanvas: HTMLCanvasElement;
  landBiomeCanvas: HTMLCanvasElement;
  hillshadeCanvas: HTMLCanvasElement;
}

let cachedTerrainTextures: TerrainTextures | null = null;
let cachedPreparedCountries: PreparedCountry[] | null = null;
let cachedAllLandPath: Path2D | null = null;
// Compact cartographic abbreviations for extra-long regional labels at medium zoom
const SHORT_REGION_LABELS: Record<string, string> = {
  'IT-32': 'TRENTINO-A.A.',
  'IT-36': 'FRIULI-V.G.',
  'IT-45': 'EMILIA-ROM.',
  'FR-ARA': 'AUVERGNE-R.A.',
  'FR-NAQ': 'N.-AQUITAINE',
  'FR-PAC': 'PROVENZA-ALPI',
  'FR-BFC': 'BORGOGNA-F.C.',
  'FR-CVL': 'CENTRO-LOIRA',
  'FR-PDL': 'PAESI LOIRA',
  'ES-CL': 'CASTIGLIA-LEÓN',
  'ES-CM': 'CASTIGLIA-MANCIA',
  'ES-MD': 'MADRID',
  'ES-MC': 'MURCIA',
  'ES-VC': 'VALENCIA',
  'GB-UKE': 'YORKSHIRE',
  'GB-UKF': 'MIDLANDS EST',
  'GB-UKG': 'MIDLANDS OV.',
  'GB-UKH': 'EST INGHILT.',
  'GB-UKI': 'LONDRA',
  'GB-NIR': 'IRLANDA NORD',
  'BE-BRU': 'BRUXELLES',
  'DE-NW': 'RENANIA-VEST.',
  'DE-MV': 'MECLEMBURGO',
  'DE-BW': 'BADEN-WÜRTT.',
  'DE-RP': 'RENANIA-PAL.',
  'DE-SH': 'SCHLESWIG-H.',
  'DE-ST': 'SASSONIA-ANH.',
};

const PROV_GRID_STEP = 4; // 4 deg x 4 deg spatial buckets for O(1) regional hit-testing
const PROV_GRID_COLS = Math.ceil(360 / PROV_GRID_STEP); // 90
const PROV_GRID_ROWS = Math.ceil(180 / PROV_GRID_STEP); // 45

interface PreparedProvince {
  id: string;
  iso2: string;
  name: string;
  upperName: string;
  shortUpperName: string;
  path: Path2D;
  rings: Array<Array<[number, number]>>;
  minX: number;
  maxX: number;
  minY: number;
  maxY: number;
  minLon: number;
  maxLon: number;
  minLat: number;
  maxLat: number;
  labelX: number;
  labelY: number;
  labelSpanX: number;
  areaScore: number;
}

interface PreparedProvinceIndex {
  provinces: PreparedProvince[];
  grid: Array<PreparedProvince[] | null>;
}

let cachedPreparedProvinceIndex: PreparedProvinceIndex | null = null;
let cachedRegionalBordersCanvas: HTMLCanvasElement | null = null;

function getRegionalBordersCanvas(provinces: PreparedProvince[]): HTMLCanvasElement {
  if (cachedRegionalBordersCanvas) return cachedRegionalBordersCanvas;
  const c = document.createElement('canvas');
  c.width = MAP_W;
  c.height = MAP_H;
  const bCtx = c.getContext('2d')!;
  bCtx.lineJoin = 'round';
  bCtx.lineCap = 'round';
  bCtx.strokeStyle = 'rgba(16, 20, 26, 0.54)';
  bCtx.lineWidth = 0.72;

  for (let i = 0; i < provinces.length; i++) {
    const p = provinces[i];
    bCtx.stroke(p.path);
    if (p.maxX > MAP_W) {
      bCtx.save();
      bCtx.translate(-MAP_W, 0);
      bCtx.stroke(p.path);
      bCtx.restore();
    }
    if (p.minX < 0) {
      bCtx.save();
      bCtx.translate(MAP_W, 0);
      bCtx.stroke(p.path);
      bCtx.restore();
    }
  }
  cachedRegionalBordersCanvas = c;
  return c;
}

function prepareMapProvinces(): PreparedProvinceIndex {
  if (cachedPreparedProvinceIndex) return cachedPreparedProvinceIndex;

  const prepared: PreparedProvince[] = [];
  const grid: Array<PreparedProvince[] | null> = new Array(PROV_GRID_COLS * PROV_GRID_ROWS).fill(null);

  for (const province of loadMapProvinces()) {
    const path = new Path2D();
    const rings: Array<Array<[number, number]>> = [];
    let minX = Infinity;
    let maxX = -Infinity;
    let minY = Infinity;
    let maxY = -Infinity;
    let minLon = Infinity;
    let maxLon = -Infinity;
    let minLat = Infinity;
    let maxLat = -Infinity;
    let primarySpanX = 12;
    let primarySpanY = 12;

    for (let rIdx = 0; rIdx < province.rings.length; rIdx++) {
      const ring = unwrapRingLon(province.rings[rIdx]);
      if (ring.length < 3) continue;
      rings.push(ring);

      let rMinX = Infinity;
      let rMaxX = -Infinity;
      let rMinY = Infinity;
      let rMaxY = -Infinity;
      for (let i = 0; i < ring.length; i++) {
        const [lon, lat] = ring[i];
        const x = lonToMapX(lon);
        const y = latToMapY(lat);
        if (i === 0) path.moveTo(x, y);
        else path.lineTo(x, y);
        if (x < rMinX) rMinX = x;
        if (x > rMaxX) rMaxX = x;
        if (y < rMinY) rMinY = y;
        if (y > rMaxY) rMaxY = y;
        if (x < minX) minX = x;
        if (x > maxX) maxX = x;
        if (y < minY) minY = y;
        if (y > maxY) maxY = y;
        if (lon < minLon) minLon = lon;
        if (lon > maxLon) maxLon = lon;
        if (lat < minLat) minLat = lat;
        if (lat > maxLat) maxLat = lat;
      }
      path.closePath();
      // rings[0] is sorted largest landmass first -> size regional label to main landmass
      if (rIdx === 0) {
        primarySpanX = Math.max(4, rMaxX - rMinX);
        primarySpanY = Math.max(4, rMaxY - rMinY);
      }
    }
    if (rings.length === 0) continue;

    const anchorLon = province.center ? province.center[0] : (minLon + maxLon) * 0.5;
    const anchorLat = province.center ? province.center[1] : (minLat + maxLat) * 0.5;
    const labelX = ((lonToMapX(anchorLon) % MAP_W) + MAP_W) % MAP_W;
    const labelY = latToMapY(anchorLat);
    const upperName = province.name.toUpperCase();
    const shortUpperName = SHORT_REGION_LABELS[province.id] ?? upperName;
    const areaScore = Math.max(0.05, province.areaDeg2 ?? (maxLon - minLon) * (maxLat - minLat) * 0.6);
    const labelSpan = Math.max(primarySpanX, primarySpanY * 0.82);

    const item: PreparedProvince = {
      id: province.id,
      iso2: province.iso2,
      name: province.name,
      upperName,
      shortUpperName,
      path,
      rings,
      minX,
      maxX,
      minY,
      maxY,
      minLon,
      maxLon,
      minLat,
      maxLat,
      labelX,
      labelY,
      labelSpanX: labelSpan,
      areaScore,
    };
    prepared.push(item);

    // Populate O(1) 4x4 deg spatial grid for instant hover hit-testing
    const r0 = Math.max(0, Math.min(PROV_GRID_ROWS - 1, Math.floor((minLat + 90) / PROV_GRID_STEP)));
    const r1 = Math.max(0, Math.min(PROV_GRID_ROWS - 1, Math.floor((maxLat + 90) / PROV_GRID_STEP)));
    if (maxLon - minLon <= 180) {
      let cMin = Math.floor((minLon + 180) / PROV_GRID_STEP);
      let cMax = Math.floor((maxLon + 180) / PROV_GRID_STEP);
      for (let r = r0; r <= r1; r++) {
        const rowOff = r * PROV_GRID_COLS;
        for (let cRaw = cMin; cRaw <= cMax; cRaw++) {
          const c = ((cRaw % PROV_GRID_COLS) + PROV_GRID_COLS) % PROV_GRID_COLS;
          let cell = grid[rowOff + c];
          if (!cell) {
            cell = [];
            grid[rowOff + c] = cell;
          }
          cell.push(item);
        }
      }
    } else {
      for (let r = r0; r <= r1; r++) {
        const rowOff = r * PROV_GRID_COLS;
        for (let c = 0; c < PROV_GRID_COLS; c++) {
          let cell = grid[rowOff + c];
          if (!cell) {
            cell = [];
            grid[rowOff + c] = cell;
          }
          cell.push(item);
        }
      }
    }
  }

  // Sort largest regions first so prominent regional labels always get collision priority
  prepared.sort((a, b) => b.areaScore - a.areaScore);

  cachedPreparedProvinceIndex = { provinces: prepared, grid };
  return cachedPreparedProvinceIndex;
}

function pointInPreparedProvince(lon: number, lat: number, province: PreparedProvince): boolean {
  if (lat < province.minLat || lat > province.maxLat) return false;
  for (let i = 0; i < province.rings.length; i++) {
    const ring = province.rings[i];
    if (
      (lon >= province.minLon && lon <= province.maxLon && pointInRing(lon, lat, ring)) ||
      (lon + 360 >= province.minLon && lon + 360 <= province.maxLon && pointInRing(lon + 360, lat, ring)) ||
      (lon - 360 >= province.minLon && lon - 360 <= province.maxLon && pointInRing(lon - 360, lat, ring))
    ) {
      return true;
    }
  }
  return false;
}

function pickPreparedProvinceAt(
  lon: number,
  lat: number,
  grid: Array<PreparedProvince[] | null>
): PreparedProvince | null {
  if (lat < -90 || lat > 90) return null;
  let normLon = lon;
  while (normLon > 180) normLon -= 360;
  while (normLon < -180) normLon += 360;
  const col = Math.max(0, Math.min(PROV_GRID_COLS - 1, Math.floor((normLon + 180) / PROV_GRID_STEP)));
  const row = Math.max(0, Math.min(PROV_GRID_ROWS - 1, Math.floor((lat + 90) / PROV_GRID_STEP)));
  const cell = grid[row * PROV_GRID_COLS + col];
  if (!cell) return null;
  for (let i = 0; i < cell.length; i++) {
    if (pointInPreparedProvince(normLon, lat, cell[i])) return cell[i];
  }
  return null;
}

function prepareCountriesAndPaths(): {
  countries: PreparedCountry[];
  allLandPath: Path2D;
} {
  if (cachedPreparedCountries && cachedAllLandPath) {
    return { countries: cachedPreparedCountries, allLandPath: cachedAllLandPath };
  }

  const features: GeoCountryFeature[] = loadDetailedMapGeography();
  const countries: PreparedCountry[] = [];
  const allLandPath = new Path2D();

  for (const feat of features) {
    const path = new Path2D();
    const hitPolygons: HitPolygon[] = [];
    let minX = Infinity;
    let maxX = -Infinity;
    let minY = Infinity;
    let maxY = -Infinity;
    let bestPolyArea = -1;
    let bestLabelX = lonToMapX(feat.centroid[1]);
    let bestLabelY = latToMapY(feat.centroid[0]);
    let bestSpanX = 24;

    for (const poly of feat.polygons) {
      if (!poly || poly.length === 0) continue;
      const outerRaw = poly[0];
      if (!outerRaw || outerRaw.length < 3) continue;

      const outer = unwrapRingLon(outerRaw);
      if (outer.length < 3) continue;

      let lonSum = 0;
      let pMinLon = Infinity;
      let pMaxLon = -Infinity;
      let pMinLat = Infinity;
      let pMaxLat = -Infinity;

      for (let i = 0; i < outer.length; i++) {
        const [lo, la] = outer[i];
        lonSum += lo;
        if (lo < pMinLon) pMinLon = lo;
        if (lo > pMaxLon) pMaxLon = lo;
        if (la < pMinLat) pMinLat = la;
        if (la > pMaxLat) pMaxLat = la;
      }
      const refLon = lonSum / outer.length;

      // Skip tiny polygons purely outside projected latitudes
      if (pMaxLat < LAT_MIN - 2) continue;

      const holes: Array<Array<[number, number]>> = [];
      for (let r = 1; r < poly.length; r++) {
        const hole = unwrapRingLon(poly[r], refLon);
        if (hole.length >= 3) holes.push(hole);
      }

      hitPolygons.push({
        outer,
        holes,
        minLon: pMinLon,
        maxLon: pMaxLon,
        minLat: pMinLat,
        maxLat: pMaxLat,
      });

      // Add outer ring & holes to Path2D in map coordinates
      const addRingToPaths = (ring: Array<[number, number]>, shiftX: number) => {
        for (let i = 0; i < ring.length; i++) {
          const x = lonToMapX(ring[i][0]) + shiftX;
          const y = latToMapY(ring[i][1]);
          if (i === 0) {
            path.moveTo(x, y);
            allLandPath.moveTo(x, y);
          } else {
            path.lineTo(x, y);
            allLandPath.lineTo(x, y);
          }
          if (shiftX === 0) {
            if (x < minX) minX = x;
            if (x > maxX) maxX = x;
            if (y < minY) minY = y;
            if (y > maxY) maxY = y;
          }
        }
        path.closePath();
        allLandPath.closePath();
      };

      // Primary unwrapped polygon in Path2D (clean single copy; baking loops wrapShifts, live view loops tiles)
      addRingToPaths(outer, 0);
      for (const h of holes) addRingToPaths(h, 0);

      // Compute polygon screen-space bbox & area for optimal HOI4 label placement
      const spanX = Math.abs(lonToMapX(pMaxLon) - lonToMapX(pMinLon));
      const spanY = Math.abs(latToMapY(pMinLat) - latToMapY(pMaxLat));
      const approxArea = spanX * spanY;
      if (approxArea > bestPolyArea) {
        bestPolyArea = approxArea;
        bestSpanX = spanX;
        // Use unwrapped polygon centroid in map space
        let sx = 0;
        let sy = 0;
        for (let i = 0; i < outer.length; i++) {
          sx += lonToMapX(outer[i][0]);
          sy += latToMapY(outer[i][1]);
        }
        bestLabelX = ((sx / outer.length) % MAP_W + MAP_W) % MAP_W;
        bestLabelY = sy / outer.length;
      }
    }

    if (hitPolygons.length === 0) continue;

    // Fine-tune visual label anchors for irregular/multi-part flagship nations
    const LABEL_ANCHOR_OVERRIDES: Record<string, [number, number]> = {
      '380': [42.6, 12.6], // Italia (peninsula spine)
      '250': [46.6, 2.5], // Francia (metropolitan)
      '840': [39.4, -98.5], // Stati Uniti (contiguous)
      '643': [60.8, 60.0], // Russia (visible prominently across Eurasia & Europe views)
      '578': [61.5, 9.2], // Norvegia (southern/central bulk)
      '752': [62.2, 15.5], // Svezia
      '392': [36.4, 138.3], // Giappone (Honshu)
      '826': [54.2, -2.4], // Regno Unito
      '124': [57.2, -102.0], // Canada
      '360': [-1.5, 114.5], // Indonesia
      '152': [-33.5, -70.6], // Cile
      '032': [-35.5, -65.0], // Argentina
      '156': [35.8, 103.5], // Cina
    };
    if (LABEL_ANCHOR_OVERRIDES[feat.isoNum]) {
      const [la, lo] = LABEL_ANCHOR_OVERRIDES[feat.isoNum];
      bestLabelX = lonToMapX(lo);
      bestLabelY = latToMapY(la);
    }

    const wrapShifts = [0];
    if (maxX > MAP_W) wrapShifts.push(-MAP_W);
    if (minX < 0) wrapShifts.push(MAP_W);

    countries.push({
      isoNum: feat.isoNum,
      englishName: feat.englishName,
      path,
      minX,
      maxX,
      minY,
      maxY,
      wrapShifts,
      hitPolygons,
      labelX: bestLabelX,
      labelY: bestLabelY,
      labelSpanX: bestSpanX,
      areaWeight: feat.areaWeight ?? 1,
    });
  }

  cachedPreparedCountries = countries;
  cachedAllLandPath = allLandPath;
  return { countries, allLandPath };
}

function generateTerrainTextures(allLandPath: Path2D): TerrainTextures {
  if (cachedTerrainTextures) return cachedTerrainTextures;

  // Compute physical elevation + biome + hillshade on a fast 1024x482 raster grid (~45ms)
  const TW = 1024;
  const TH = Math.round((TW * MAP_H) / MAP_W);

  const elevGrid = new Float32Array(TW * TH);
  const biomeCanvasSmall = document.createElement('canvas');
  biomeCanvasSmall.width = TW;
  biomeCanvasSmall.height = TH;
  const biomeCtx = biomeCanvasSmall.getContext('2d')!;
  const biomeImg = biomeCtx.createImageData(TW, TH);
  const bData = biomeImg.data;

  const oceanSmall = document.createElement('canvas');
  oceanSmall.width = TW;
  oceanSmall.height = TH;
  const oceanSmallCtx = oceanSmall.getContext('2d')!;
  const oceanImg = oceanSmallCtx.createImageData(TW, TH);
  const oData = oceanImg.data;

  // Precompute cosine/sine for mountain belts
  const belts = MOUNTAIN_BELTS.map((b) => {
    const rad = b.angleDeg * DEG2RAD;
    return {
      ...b,
      cosA: Math.cos(rad),
      sinA: Math.sin(rad),
    };
  });

  // Pass 1: Elevation field, land biome base colors & textured naval ocean
  for (let py = 0; py < TH; py++) {
    const v = py / TH;
    const lat = mapYToLat(v * MAP_H);
    const absLat = Math.abs(lat);

    for (let px = 0; px < TW; px++) {
      const u = px / TW;
      const lon = u * 360 - 180;
      const idx = py * TW + px;

      // Broad terrain undulation + medium ridges + fine grain
      const macro = fbmWrap(u, v, 10, 5, 4);
      const ridge = ridgedWrap(u, v, 26, 13);
      const grain = hash2i(px * 3 + 7, py * 3 + 13) - 0.5;

      // Mountain belts contribution
      let mtn = 0;
      for (let b = 0; b < belts.length; b++) {
        const mb = belts[b];
        let dLon = lon - mb.lon;
        if (dLon > 180) dLon -= 360;
        if (dLon < -180) dLon += 360;
        const dLat = lat - mb.lat;
        if (Math.abs(dLat) > mb.rLat * 2.6 || Math.abs(dLon) > mb.rLon * 2.6) continue;

        const rx = dLon * mb.cosA + dLat * mb.sinA;
        const ry = -dLon * mb.sinA + dLat * mb.cosA;
        const dist2 = (rx * rx) / (mb.rLon * mb.rLon) + (ry * ry) / (mb.rLat * mb.rLat);
        if (dist2 < 4.5) {
          const g = Math.exp(-dist2 * 1.15) * mb.height;
          if (g > mtn) mtn = g;
        }
      }

      const elev = macro * 0.32 + mtn * (0.48 + 0.65 * ridge) + ridge * 0.14;
      elevGrid[idx] = elev;

      // Muted HOI4 physical biome base color (olive-khaki plains -> dry ochre desert -> dark taiga -> rocky alpine)
      let r = 104;
      let g = 107;
      let b = 88;

      // Latitude temperature gradient
      const polarFactor = Math.max(0, Math.min(1, (absLat - 57) / 17));
      const subtropFactor = Math.max(0, 1 - Math.abs(absLat - 25) / 14) * 0.28;

      // Apply warm dry subtropics slightly
      r += subtropFactor * 22;
      g += subtropFactor * 14;
      b -= subtropFactor * 4;

      // Apply named biome regions smoothly
      let desertW = 0;
      let forestW = 0;
      let tundraW = polarFactor * 0.72;

      for (let bp = 0; bp < BIOME_PATCHES.length; bp++) {
        const patch = BIOME_PATCHES[bp];
        let dLon = lon - patch.lon;
        if (dLon > 180) dLon -= 360;
        if (dLon < -180) dLon += 360;
        const dLat = lat - patch.lat;
        if (Math.abs(dLat) > patch.rLat * 2.2 || Math.abs(dLon) > patch.rLon * 2.2) continue;
        const d2 = (dLon * dLon) / (patch.rLon * patch.rLon) + (dLat * dLat) / (patch.rLat * patch.rLat);
        if (d2 < 3.5) {
          const w = Math.exp(-d2 * 0.95) * patch.strength;
          if (patch.kind === 'desert') desertW = Math.max(desertW, w);
          else if (patch.kind === 'forest') forestW = Math.max(forestW, w);
          else tundraW = Math.max(tundraW, w);
        }
      }

      // Blend forest (muted deep olive-sage)
      if (forestW > 0) {
        const k = Math.min(0.85, forestW);
        r = r + (72 - r) * k;
        g = g + (85 - g) * k;
        b = b + (69 - b) * k;
      }
      // Blend desert (muted sandstone-parchment)
      if (desertW > 0) {
        const k = Math.min(0.88, desertW);
        r = r + (142 - r) * k;
        g = g + (131 - g) * k;
        b = b + (107 - b) * k;
      }
      // Blend tundra / arctic stone
      if (tundraW > 0) {
        const k = Math.min(0.85, tundraW);
        r = r + (122 - r) * k;
        g = g + (129 - g) * k;
        b = b + (130 - b) * k;
      }
      // High-altitude rocky ridges & subtle snow caps
      if (elev > 0.62) {
        const rockK = Math.min(0.75, (elev - 0.62) * 1.45);
        r = r + (134 - r) * rockK;
        g = g + (132 - g) * rockK;
        b = b + (125 - b) * rockK;
      }
      if (elev > 0.98) {
        const snowK = Math.min(0.55, (elev - 0.98) * 1.6);
        r = r + (178 - r) * snowK;
        g = g + (182 - g) * snowK;
        b = b + (184 - b) * snowK;
      }

      // Subtle paper/parchment variation
      const mod = (macro - 0.5) * 18 + grain * 7;
      const p4 = idx * 4;
      bData[p4] = Math.max(30, Math.min(210, r + mod));
      bData[p4 + 1] = Math.max(30, Math.min(210, g + mod));
      bData[p4 + 2] = Math.max(30, Math.min(210, b + mod));
      bData[p4 + 3] = 255;

      // Textured HOI4 matte naval ocean (deep steel-blue with subtle abyssal currents & grain)
      const seaNoise = fbmWrap(u + 0.37, v + 0.21, 14, 7, 3);
      const seaLatShade = 1 - Math.min(1, absLat / 85) * 0.22;
      const seaWave = (seaNoise - 0.5) * 15 + grain * 5;
      oData[p4] = Math.max(16, Math.min(54, 28 * seaLatShade + seaWave * 0.65));
      oData[p4 + 1] = Math.max(26, Math.min(72, 43 * seaLatShade + seaWave * 0.85));
      oData[p4 + 2] = Math.max(36, Math.min(90, 58 * seaLatShade + seaWave));
      oData[p4 + 3] = 255;
    }
  }

  biomeCtx.putImageData(biomeImg, 0, 0);
  oceanSmallCtx.putImageData(oceanImg, 0, 0);

  // Pass 2: Directional NW->SE hillshade texture (neutral 128 grey, brighter NW slopes, darker SE shadows)
  const hsSmall = document.createElement('canvas');
  hsSmall.width = TW;
  hsSmall.height = TH;
  const hsCtx = hsSmall.getContext('2d')!;
  const hsImg = hsCtx.createImageData(TW, TH);
  const hData = hsImg.data;

  // Light vector from NW (-0.64, -0.60, 0.48)
  const lx = -0.64;
  const ly = -0.6;
  const lz = 0.48;

  for (let py = 0; py < TH; py++) {
    const pyUp = Math.max(0, py - 1);
    const pyDn = Math.min(TH - 1, py + 1);
    for (let px = 0; px < TW; px++) {
      const pxL = (px - 1 + TW) % TW;
      const pxR = (px + 1) % TW;

      const dzdx = (elevGrid[py * TW + pxR] - elevGrid[py * TW + pxL]) * 5.2;
      const dzdy = (elevGrid[pyDn * TW + px] - elevGrid[pyUp * TW + px]) * 5.2;

      // Surface normal (-dzdx, -dzdy, 1) normalized
      const invLen = 1 / Math.sqrt(dzdx * dzdx + dzdy * dzdy + 1);
      const nx = -dzdx * invLen;
      const ny = -dzdy * invLen;
      const nz = invLen;

      const dot = nx * lx + ny * ly + nz * lz;
      // Map dot around neutral 128 for soft-light compositing over political fills
      const shade = Math.max(24, Math.min(238, Math.round(128 + (dot - 0.48) * 195)));
      const p4 = (py * TW + px) * 4;
      hData[p4] = shade;
      hData[p4 + 1] = shade;
      hData[p4 + 2] = Math.max(20, shade - 4);
      hData[p4 + 3] = 255;
    }
  }
  hsCtx.putImageData(hsImg, 0, 0);

  // Upscale smoothly into full MAP_W x MAP_H base canvases + bake HOI4 ocean shelves & nautical grid
  const oceanCanvas = document.createElement('canvas');
  oceanCanvas.width = MAP_W;
  oceanCanvas.height = MAP_H;
  const oCtx = oceanCanvas.getContext('2d')!;
  oCtx.imageSmoothingEnabled = true;
  oCtx.drawImage(oceanSmall, 0, 0, MAP_W, MAP_H);

  // Subtle nautical staff-map graticule strictly on the ocean layer
  oCtx.save();
  oCtx.lineWidth = 1.1;
  oCtx.strokeStyle = HOI4_MAP_COLORS.graticule;
  for (let lon = -180; lon <= 180; lon += 15) {
    const x = lonToMapX(lon);
    oCtx.beginPath();
    oCtx.moveTo(x, 0);
    oCtx.lineTo(x, MAP_H);
    oCtx.stroke();
  }
  for (let lat = -45; lat <= 75; lat += 15) {
    const y = latToMapY(lat);
    oCtx.beginPath();
    oCtx.moveTo(0, y);
    oCtx.lineTo(MAP_W, y);
    oCtx.stroke();
  }
  // Faint dashed Equator & Tropics
  oCtx.setLineDash([10, 8]);
  oCtx.strokeStyle = HOI4_MAP_COLORS.graticuleMajor;
  oCtx.lineWidth = 1.25;
  for (const majorLat of [0, 23.5, -23.5]) {
    const y = latToMapY(majorLat);
    oCtx.beginPath();
    oCtx.moveTo(0, y);
    oCtx.lineTo(MAP_W, y);
    oCtx.stroke();
  }
  oCtx.restore();

  // HOI4 Coastal Shallow-Water Bathymetry Shelves & Land Drop Shadow around every coastline
  // Draw across [-MAP_W, 0, +MAP_W] so antimeridian landmasses (Russia/Fiji) wrap seamlessly
  oCtx.save();
  oCtx.lineJoin = 'round';
  oCtx.lineCap = 'round';

  for (const sx of [-MAP_W, 0, MAP_W]) {
    oCtx.save();
    oCtx.translate(sx, 0);
    oCtx.strokeStyle = 'rgba(48, 76, 96, 0.24)';
    oCtx.lineWidth = 34;
    oCtx.stroke(allLandPath);

    oCtx.strokeStyle = 'rgba(64, 98, 120, 0.30)';
    oCtx.lineWidth = 17;
    oCtx.stroke(allLandPath);

    oCtx.strokeStyle = 'rgba(86, 124, 144, 0.28)';
    oCtx.lineWidth = 7;
    oCtx.stroke(allLandPath);

    // Crisp subtle shoreline drop shadow
    oCtx.save();
    oCtx.translate(2.5, 2.5);
    oCtx.strokeStyle = 'rgba(7, 11, 16, 0.55)';
    oCtx.lineWidth = 4.5;
    oCtx.stroke(allLandPath);
    oCtx.restore();
    oCtx.restore();
  }
  oCtx.restore();

  const landBiomeCanvas = document.createElement('canvas');
  landBiomeCanvas.width = MAP_W;
  landBiomeCanvas.height = MAP_H;
  const lbCtx = landBiomeCanvas.getContext('2d')!;
  lbCtx.imageSmoothingEnabled = true;
  lbCtx.drawImage(biomeCanvasSmall, 0, 0, MAP_W, MAP_H);

  const hillshadeCanvas = document.createElement('canvas');
  hillshadeCanvas.width = MAP_W;
  hillshadeCanvas.height = MAP_H;
  const hsFullCtx = hillshadeCanvas.getContext('2d')!;
  hsFullCtx.imageSmoothingEnabled = true;
  hsFullCtx.drawImage(hsSmall, 0, 0, MAP_W, MAP_H);

  cachedTerrainTextures = {
    oceanCanvas,
    landBiomeCanvas,
    hillshadeCanvas,
  };
  return cachedTerrainTextures;
}

function createWarHatchPattern(ctx: CanvasRenderingContext2D): CanvasPattern | null {
  const patCanvas = document.createElement('canvas');
  patCanvas.width = 16;
  patCanvas.height = 16;
  const pCtx = patCanvas.getContext('2d');
  if (!pCtx) return null;
  pCtx.strokeStyle = 'rgba(138, 36, 38, 0.48)';
  pCtx.lineWidth = 2.4;
  pCtx.beginPath();
  pCtx.moveTo(-4, 16);
  pCtx.lineTo(16, -4);
  pCtx.moveTo(0, 20);
  pCtx.lineTo(20, 0);
  pCtx.stroke();
  return ctx.createPattern(patCanvas, 'repeat');
}

function drawStar(
  ctx: CanvasRenderingContext2D,
  cx: number,
  cy: number,
  outerR: number,
  innerR: number
): void {
  ctx.beginPath();
  for (let i = 0; i < 10; i++) {
    const angle = -Math.PI / 2 + (i * Math.PI) / 5;
    const r = i % 2 === 0 ? outerR : innerR;
    const x = cx + Math.cos(angle) * r;
    const y = cy + Math.sin(angle) * r;
    if (i === 0) ctx.moveTo(x, y);
    else ctx.lineTo(x, y);
  }
  ctx.closePath();
}

function shortestWrappedDx(x1: number, x2: number): number {
  let dx = x2 - x1;
  if (dx > MAP_W * 0.5) dx -= MAP_W;
  if (dx < -MAP_W * 0.5) dx += MAP_W;
  return dx;
}

interface CameraState {
  cx: number; // world map center X in [0, MAP_W)
  cy: number; // world map center Y in [0, MAP_H]
  zoom: number; // scale multiplier: 1 = full world width fits nicely, higher = zoomed in
  targetZoom: number; // smooth zoom target for silky wheel interpolation
  zoomAnchorScreenX: number;
  zoomAnchorScreenY: number;
  hasZoomAnchor: boolean;
  vx: number;
  vy: number;
}

interface CachedMapArc {
  x1: number;
  y1: number;
  x2: number;
  y2: number;
  speed: number;
  phase: number;
}

interface CachedMapPoint {
  mx: number;
  my: number;
}

interface CachedPlantMarker {
  mx: number;
  my: number;
  strokeColor: string;
  dotColor: string;
}

interface CameraTween {
  startCx: number;
  startCy: number;
  startZoom: number;
  endCx: number;
  endCy: number;
  endZoom: number;
  startTime: number;
  duration: number;
}

export const WorldMapHOI4: React.FC<WorldMapHOI4Props> = React.memo(({
  nations,
  playerNationIso,
  selectedNationIso,
  mapMode,
  activeWars,
  focusTarget,
  inMenu = false,
  graphicsSettings,
  onFpsUpdate,
  onSelectNation,
  onHoverNation,
}) => {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  const resolvedGraphics: MapGraphicsSettings = graphicsSettings ?? DEFAULT_MAP_GRAPHICS;

  // Latest props in refs for zero-overhead 60fps+ animation loop
  const nationsRef = useRef(nations);
  const playerIsoRef = useRef(playerNationIso);
  const selectedIsoRef = useRef(selectedNationIso);
  const mapModeRef = useRef(mapMode);
  const activeWarsRef = useRef(activeWars);
  const inMenuRef = useRef(inMenu);
  const graphicsRef = useRef<MapGraphicsSettings>(resolvedGraphics);
  const onFpsUpdateRef = useRef(onFpsUpdate);
  const onSelectRef = useRef(onSelectNation);
  const onHoverRef = useRef(onHoverNation);

  nationsRef.current = nations;
  playerIsoRef.current = playerNationIso;
  selectedIsoRef.current = selectedNationIso;
  mapModeRef.current = mapMode;
  activeWarsRef.current = activeWars;
  inMenuRef.current = inMenu;
  graphicsRef.current = resolvedGraphics;
  onFpsUpdateRef.current = onFpsUpdate;
  onSelectRef.current = onSelectNation;
  onHoverRef.current = onHoverNation;

  // Imperative map resources
  const compositeCanvasRef = useRef<HTMLCanvasElement | null>(null);
  const countriesRef = useRef<PreparedCountry[]>([]);
  const allLandPathRef = useRef<Path2D | null>(null);
  const hoveredIsoRef = useRef<string | null>(null);
  const hoveredProvinceRef = useRef<PreparedProvince | null>(null);
  const lastFocusNonceRef = useRef<number | null>(null);
  const keysHeldRef = useRef<Set<string>>(new Set());
  const applyDprResizeRef = useRef<() => void>(() => {});

  // Pre-projected cached tactical overlays (updated only when nations/wars/player/selection change)
  const unrestMarkersRef = useRef<CachedMapPoint[]>([]);
  const warBeaconsRef = useRef<CachedMapPoint[]>([]);
  const warArcsRef = useRef<CachedMapArc[]>([]);
  const tradeArcsRef = useRef<CachedMapArc[]>([]);
  const energyArcsRef = useRef<CachedMapArc[]>([]);
  const plantMarkersRef = useRef<CachedPlantMarker[]>([]);
  const playerCapitalRef = useRef<CachedMapPoint | null>(null);
  const selectedCapitalRef = useRef<CachedMapPoint | null>(null);
  const upperLabelMapRef = useRef<Map<string, string>>(new Map());

  // Default camera: framed cleanly over Europe & Mediterranean like HOI4 opening view
  const cameraRef = useRef<CameraState>({
    cx: lonToMapX(14),
    cy: latToMapY(44),
    zoom: 1.55,
    targetZoom: 1.55,
    zoomAnchorScreenX: 0,
    zoomAnchorScreenY: 0,
    hasZoomAnchor: false,
    vx: 0,
    vy: 0,
  });
  const tweenRef = useRef<CameraTween | null>(null);

  // Sync cached unrest markers, war arcs/beacons, trade/energy routes, power plants & uppercase labels
  useEffect(() => {
    const warIsos = new Set<string>();
    const warArcs: CachedMapArc[] = [];
    const warBeacons: CachedMapPoint[] = [];

    for (let i = 0; i < activeWars.length; i++) {
      const w = activeWars[i];
      const atk = nations[w.attackerIso];
      const def = nations[w.defenderIso];
      if (atk && !warIsos.has(atk.isoNum)) {
        warIsos.add(atk.isoNum);
        warBeacons.push({ mx: lonToMapX(atk.lon), my: latToMapY(atk.lat) });
      }
      if (def && !warIsos.has(def.isoNum)) {
        warIsos.add(def.isoNum);
        warBeacons.push({ mx: lonToMapX(def.lon), my: latToMapY(def.lat) });
      }
      if (atk && def) {
        const x1 = lonToMapX(atk.lon);
        const y1 = latToMapY(atk.lat);
        const x2 = x1 + shortestWrappedDx(x1, lonToMapX(def.lon));
        const y2 = latToMapY(def.lat);
        warArcs.push({
          x1,
          y1,
          x2,
          y2,
          speed: 0.26,
          phase: (i * 0.31) % 1,
        });
      }
    }

    const unrestMarkers: CachedMapPoint[] = [];
    const upperMap = upperLabelMapRef.current;
    const allNations = Object.values(nations);
    for (let i = 0; i < allNations.length; i++) {
      const n = allNations[i];
      if (!upperMap.has(n.isoNum)) {
        upperMap.set(n.isoNum, (SHORT_MAP_LABELS[n.isoNum] ?? n.name).toUpperCase());
      }
      if (n.unrestPct > 58 && !warIsos.has(n.isoNum)) {
        unrestMarkers.push({ mx: lonToMapX(n.lon), my: latToMapY(n.lat) });
      }
    }

    const tradeArcs: CachedMapArc[] = [];
    const energyArcs: CachedMapArc[] = [];
    const plants: CachedPlantMarker[] = [];
    const player = nations[playerNationIso];

    if (player) {
      const px0 = lonToMapX(player.lon);
      const py0 = latToMapY(player.lat);
      playerCapitalRef.current = { mx: px0, my: py0 };

      for (let i = 0; i < player.tradePartners.length; i++) {
        const partnerIso = player.tradePartners[i];
        const partner = nations[partnerIso];
        if (!partner || partnerIso === playerNationIso) continue;
        const x2 = px0 + shortestWrappedDx(px0, lonToMapX(partner.lon));
        tradeArcs.push({
          x1: px0,
          y1: py0,
          x2,
          y2: latToMapY(partner.lat),
          speed: 0.14 + (i % 3) * 0.02,
          phase: (i * 0.29) % 1,
        });
      }

      for (let i = 0; i < player.energyPartners.length; i++) {
        const partnerIso = player.energyPartners[i];
        const partner = nations[partnerIso];
        if (!partner || partnerIso === playerNationIso) continue;
        const x2 = px0 + shortestWrappedDx(px0, lonToMapX(partner.lon));
        energyArcs.push({
          x1: px0,
          y1: py0,
          x2,
          y2: latToMapY(partner.lat),
          speed: 0.18 + (i % 3) * 0.03,
          phase: (i * 0.37 + 0.4) % 1,
        });
      }

      const used: Array<{ lat: number; lon: number }> = [];
      for (let i = 0; i < player.powerPlants.length; i++) {
        const plant = player.powerPlants[i];
        let pLat = plant.lat;
        let pLon = plant.lon;
        let col = 0;
        for (let u = 0; u < used.length; u++) {
          if (Math.hypot(used[u].lat - pLat, used[u].lon - pLon) < 0.25) col++;
        }
        if (col > 0) {
          const a = col * 2.39996;
          pLat += Math.sin(a) * (0.32 + col * 0.12);
          pLon += Math.cos(a) * (0.38 + col * 0.14);
        }
        used.push({ lat: pLat, lon: pLon });

        const bp = PLANT_BLUEPRINTS[plant.type];
        const building = plant.buildDaysLeft > 0;
        plants.push({
          mx: lonToMapX(pLon),
          my: latToMapY(pLat),
          strokeColor: building ? '#c9a04c' : bp?.color ?? '#8ba5b8',
          dotColor: building ? '#d8b566' : '#d8dde3',
        });
      }
    } else {
      playerCapitalRef.current = null;
    }

    warBeaconsRef.current = warBeacons;
    warArcsRef.current = warArcs;
    unrestMarkersRef.current = unrestMarkers;
    tradeArcsRef.current = tradeArcs;
    energyArcsRef.current = energyArcs;
    plantMarkersRef.current = plants;
  }, [nations, activeWars, playerNationIso]);

  // Cache selected foreign capital screen-projection source point
  useEffect(() => {
    if (selectedNationIso && selectedNationIso !== playerNationIso) {
      const sel = nations[selectedNationIso];
      selectedCapitalRef.current = sel
        ? { mx: lonToMapX(sel.lon), my: latToMapY(sel.lat) }
        : null;
    } else {
      selectedCapitalRef.current = null;
    }
  }, [nations, selectedNationIso, playerNationIso]);

  // Immediately re-apply DPR scaling when graphics quality or capDpr toggles
  useEffect(() => {
    applyDprResizeRef.current();
  }, [resolvedGraphics.quality, resolvedGraphics.capDpr]);

  // Compact fingerprint to decide when the baked political/terrain composite needs re-painting
  const bakeFingerprint = useMemo(() => {
    const warsKey = activeWars.map((w) => `${w.attackerIso}-${w.defenderIso}`).join('|');
    if (mapMode === 'political') {
      const held = Object.values(nations)
        .filter((n) => n.controllerIso && n.controllerIso !== n.isoNum)
        .map((n) => `${n.isoNum}>${n.controllerIso}`)
        .sort()
        .join(',');
      return `pol#${playerNationIso}#${warsKey}#${held}`;
    }
    if (mapMode === 'diplomacy') {
      const p = nations[playerNationIso];
      const dipSig = p
        ? `${p.alliances.join(',')}|${p.sanctionsAgainst.join(',')}|${p.sanctionedBy.join(',')}|${p.atWarWith.join(',')}`
        : '';
      // Include coarse relation buckets
      const relSig = p
        ? Object.entries(p.relations)
            .filter(([, v]) => Math.abs(v) >= 20)
            .map(([k, v]) => `${k}:${Math.round(v / 15)}`)
            .sort()
            .join(',')
        : '';
      return `dip#${playerNationIso}#${warsKey}#${dipSig}#${relSig}`;
    }
    // Data modes (gdp, energy, stability, inflation): quantized bucket fingerprint so daily micro-ticks don't spam rebakes
    const buckets = Object.values(nations)
      .map((n) => {
        if (mapMode === 'gdp') {
          const pc = (n.gdpB * 1000) / Math.max(0.05, n.populationM);
          return `${n.isoNum}:${Math.round(pc / 2500)}`;
        }
        if (mapMode === 'energy') return `${n.isoNum}:${Math.round(n.energyReserveRatio * 20)}`;
        if (mapMode === 'stability') {
          return `${n.isoNum}:${Math.round((n.stabilityPct * 0.65 + (100 - n.unrestPct) * 0.35) / 5)}`;
        }
        return `${n.isoNum}:${Math.round(n.inflationPct * 2)}`;
      })
      .join(',');
    return `${mapMode}#${playerNationIso}#${warsKey}#${buckets}`;
  }, [nations, playerNationIso, mapMode, activeWars]);

  const rebakeCompositeRef = useRef<() => void>(() => {});
  rebakeCompositeRef.current = () => {
    const compCanvas = compositeCanvasRef.current;
    const countries = countriesRef.current;
    const allLandPath = allLandPathRef.current;
    if (!compCanvas || countries.length === 0 || !allLandPath) return;

    const textures = generateTerrainTextures(allLandPath);
    const ctx = compCanvas.getContext('2d')!;

    // 1. Ocean + bathymetry shelves + nautical graticule
    ctx.globalCompositeOperation = 'source-over';
    ctx.globalAlpha = 1;
    ctx.drawImage(textures.oceanCanvas, 0, 0);

    // 2. Physical terrain biomes clipped strictly inside all landmasses (including antimeridian wrap)
    for (const sx of [-MAP_W, 0, MAP_W]) {
      ctx.save();
      ctx.translate(sx, 0);
      ctx.clip(allLandPath, 'evenodd');
      ctx.drawImage(textures.landBiomeCanvas, -sx, 0);
      ctx.restore();
    }

    // Build set of war enemies / active belligerents
    const curNations = nationsRef.current;
    const curPlayerIso = playerIsoRef.current;
    const curMode = mapModeRef.current;
    const curWars = activeWarsRef.current;
    const player = curNations[curPlayerIso];

    const warEnemies = new Set<string>();
    if (player) {
      player.atWarWith.forEach((iso) => warEnemies.add(iso));
    }
    curWars.forEach((w) => {
      if (w.attackerIso === curPlayerIso) warEnemies.add(w.defenderIso);
      if (w.defenderIso === curPlayerIso) warEnemies.add(w.attackerIso);
    });
    const allBelligerents = new Set<string>();
    curWars.forEach((w) => {
      allBelligerents.add(w.attackerIso);
      allBelligerents.add(w.defenderIso);
    });

    const warPattern = createWarHatchPattern(ctx);

    // 3. HOI4 Political Wash + Signature Thick Inner Colored Border Band per country
    const interiorAlpha = curMode === 'political' ? 0.46 : 0.6;
    const bandAlpha = curMode === 'political' ? 0.66 : 0.72;

    for (let i = 0; i < countries.length; i++) {
      const c = countries[i];
      const nation = curNations[c.isoNum];
      const isPlayer = c.isoNum === curPlayerIso;
      const tint = resolveHoi4NationTint(
        c.isoNum,
        nation,
        player,
        curMode,
        isPlayer,
        warEnemies,
        nation?.controllerIso ? curNations[nation.controllerIso] : undefined
      );

      for (let sIdx = 0; sIdx < c.wrapShifts.length; sIdx++) {
        const sx = c.wrapShifts[sIdx];
        ctx.save();
        ctx.translate(sx, 0);
        ctx.clip(c.path, 'evenodd');

        // Semi-transparent interior wash so mountains, forests & deserts breathe right through
        ctx.fillStyle = `rgba(${Math.round(tint.fill.r)}, ${Math.round(tint.fill.g)}, ${Math.round(tint.fill.b)}, ${interiorAlpha})`;
        ctx.fill(c.path, 'evenodd');

        // HOI4 signature thick inner border ribbon (clipped strictly inside the country's frontier!)
        ctx.lineJoin = 'round';
        ctx.lineCap = 'round';
        ctx.strokeStyle = `rgba(${Math.round(tint.band.r)}, ${Math.round(tint.band.g)}, ${Math.round(tint.band.b)}, ${bandAlpha * 0.62})`;
        ctx.lineWidth = 11.5;
        ctx.stroke(c.path);

        ctx.strokeStyle = `rgba(${Math.round(tint.band.r)}, ${Math.round(tint.band.g)}, ${Math.round(tint.band.b)}, ${bandAlpha})`;
        ctx.lineWidth = 4.6;
        ctx.stroke(c.path);

        // Diagonal military hatching on warring territories
        if (warPattern && (tint.isAtWar || (curMode === 'diplomacy' && allBelligerents.has(c.isoNum)))) {
          ctx.fillStyle = warPattern;
          ctx.fill(c.path, 'evenodd');
        }

        ctx.restore();
      }
    }

    // 4. Directional NW->SE 3D Topographic Hillshade Relief composited RIGHT OVER political tints
    for (const sx of [-MAP_W, 0, MAP_W]) {
      ctx.save();
      ctx.translate(sx, 0);
      ctx.clip(allLandPath, 'evenodd');
      ctx.globalCompositeOperation = 'soft-light';
      ctx.globalAlpha = 0.72;
      ctx.drawImage(textures.hillshadeCanvas, -sx, 0);
      // Subtle extra contrast pass on mountain ridges
      ctx.globalCompositeOperation = 'multiply';
      ctx.globalAlpha = 0.24;
      ctx.drawImage(textures.hillshadeCanvas, -sx, 0);
      ctx.restore();
    }

    // 5. Crisp dark ink national frontiers & coastal outline baked cleanly at 4096px
    ctx.save();
    ctx.lineJoin = 'round';
    ctx.lineCap = 'round';
    ctx.strokeStyle = 'rgba(14, 18, 23, 0.80)';
    ctx.lineWidth = 1.65;
    for (let i = 0; i < countries.length; i++) {
      const c = countries[i];
      for (let sIdx = 0; sIdx < c.wrapShifts.length; sIdx++) {
        const sx = c.wrapShifts[sIdx];
        if (sx === 0) {
          ctx.stroke(c.path);
        } else {
          ctx.save();
          ctx.translate(sx, 0);
          ctx.stroke(c.path);
          ctx.restore();
        }
      }
    }
    ctx.restore();
  };

  // Re-bake offscreen HOI4 composite when map mode or structural state changes
  useEffect(() => {
    rebakeCompositeRef.current();
  }, [bakeFingerprint]);

  // Smooth pan+zoom tween whenever focusTarget changes
  useEffect(() => {
    if (!focusTarget) return;
    if (lastFocusNonceRef.current === focusTarget.nonce) return;
    lastFocusNonceRef.current = focusTarget.nonce;

    const cam = cameraRef.current;
    // Offset slightly right while start menu occupies left side so selected country sits cleanly visible
    const menuLonOffset = inMenuRef.current ? -14 : 0;
    const targetCx = ((lonToMapX(focusTarget.lon + menuLonOffset) % MAP_W) + MAP_W) % MAP_W;
    const targetCy = latToMapY(focusTarget.lat);
    const dx = shortestWrappedDx(cam.cx, targetCx);

    const targetZoom = inMenuRef.current
      ? Math.max(1.5, Math.min(2.15, cam.zoom))
      : Math.max(2.1, Math.min(3.4, cam.zoom));

    tweenRef.current = {
      startCx: cam.cx,
      startCy: cam.cy,
      startZoom: cam.zoom,
      endCx: cam.cx + dx,
      endCy: targetCy,
      endZoom: targetZoom,
      startTime: performance.now(),
      duration: graphicsRef.current.reducedAnimations ? 260 : 780,
    };
    cam.targetZoom = targetZoom;
    cam.hasZoomAnchor = false;
    cam.vx = 0;
    cam.vy = 0;
  }, [focusTarget]);

  // Main setup, input handlers & high-FPS viewport render loop
  useEffect(() => {
    const container = containerRef.current;
    const canvas = canvasRef.current;
    if (!container || !canvas) return;

    const { countries, allLandPath } = prepareCountriesAndPaths();
    const { provinces, grid: provinceGrid } = prepareMapProvinces();
    const regionalBordersCanvas = getRegionalBordersCanvas(provinces);
    countriesRef.current = countries;
    allLandPathRef.current = allLandPath;

    const compCanvas = document.createElement('canvas');
    compCanvas.width = MAP_W;
    compCanvas.height = MAP_H;
    compositeCanvasRef.current = compCanvas;

    // Viewport-sized offscreen caches eliminate per-frame Skia Path2D / strokeText tessellation when stationary!
    const borderOverlayCanvas = document.createElement('canvas');
    const borderOverlayCtx = borderOverlayCanvas.getContext('2d')!;
    let lastBorderCacheKey = '';

    const highlightOverlayCanvas = document.createElement('canvas');
    const highlightOverlayCtx = highlightOverlayCanvas.getContext('2d')!;
    let lastHighlightCacheKey = '';

    const labelOverlayCanvas = document.createElement('canvas');
    const labelOverlayCtx = labelOverlayCanvas.getContext('2d')!;
    let lastLabelCacheKey = '';

    // Initial HOI4 bake
    rebakeCompositeRef.current();

    const ctx = canvas.getContext('2d', { alpha: false })!;
    let viewW = container.clientWidth || window.innerWidth;
    let viewH = container.clientHeight || window.innerHeight;
    let dpr = computeMapDpr(graphicsRef.current);
    let vignetteGradient: CanvasGradient | null = null;

    const buildVignetteGradient = () => {
      const vig = ctx.createRadialGradient(
        viewW * 0.5,
        viewH * 0.5,
        Math.min(viewW, viewH) * 0.34,
        viewW * 0.5,
        viewH * 0.5,
        Math.max(viewW, viewH) * 0.74
      );
      vig.addColorStop(0, 'rgba(8, 12, 16, 0)');
      vig.addColorStop(1, 'rgba(8, 12, 16, 0.38)');
      vignetteGradient = vig;
    };

    const resizeCanvas = (w: number, h: number) => {
      viewW = Math.max(1, Math.floor(w));
      viewH = Math.max(1, Math.floor(h));
      dpr = computeMapDpr(graphicsRef.current);
      const pw = Math.max(1, Math.floor(viewW * dpr));
      const ph = Math.max(1, Math.floor(viewH * dpr));
      canvas.width = pw;
      canvas.height = ph;
      borderOverlayCanvas.width = pw;
      borderOverlayCanvas.height = ph;
      highlightOverlayCanvas.width = pw;
      highlightOverlayCanvas.height = ph;
      labelOverlayCanvas.width = pw;
      labelOverlayCanvas.height = ph;
      lastBorderCacheKey = '';
      lastHighlightCacheKey = '';
      lastLabelCacheKey = '';
      buildVignetteGradient();
    };
    resizeCanvas(viewW, viewH);

    applyDprResizeRef.current = () => {
      const nextDpr = computeMapDpr(graphicsRef.current);
      if (nextDpr !== dpr) {
        resizeCanvas(viewW, viewH);
      }
    };

    // Camera coordinate conversion helpers
    const getBaseScale = () => Math.max(viewW / MAP_W, viewH / MAP_H);
    const getEffectiveScale = (zoom: number) => getBaseScale() * zoom;

    const clampCamera = (cam: CameraState) => {
      cam.zoom = Math.max(1.0, Math.min(9.5, cam.zoom));
      cam.targetZoom = Math.max(1.0, Math.min(9.5, cam.targetZoom));
      cam.cx = ((cam.cx % MAP_W) + MAP_W) % MAP_W;
      const eff = getEffectiveScale(cam.zoom);
      const halfVisH = viewH / (2 * eff);
      const minCy = Math.min(MAP_H * 0.5, halfVisH);
      const maxCy = Math.max(MAP_H * 0.5, MAP_H - halfVisH);
      cam.cy = Math.max(minCy, Math.min(maxCy, cam.cy));
    };

    const screenToMap = (sx: number, sy: number): { mx: number; my: number } => {
      const cam = cameraRef.current;
      const eff = getEffectiveScale(cam.zoom);
      const mx = cam.cx + (sx - viewW * 0.5) / eff;
      const my = cam.cy + (sy - viewH * 0.5) / eff;
      return { mx: ((mx % MAP_W) + MAP_W) % MAP_W, my };
    };

    const pickCountryAtScreen = (clientX: number, clientY: number): string | null => {
      const rect = canvas.getBoundingClientRect();
      const sx = clientX - rect.left;
      const sy = clientY - rect.top;
      const { mx, my } = screenToMap(sx, sy);
      if (my < 0 || my > MAP_H) return null;

      const lon = mapXToLon(mx);
      const lat = mapYToLat(my);
      const curNations = nationsRef.current;

      for (let i = 0; i < countries.length; i++) {
        const c = countries[i];
        if (my < c.minY || my > c.maxY) continue;
        if (!curNations[c.isoNum]) continue;
        if (pointInPreparedCountry(lon, lat, c)) {
          return c.isoNum;
        }
      }
      return null;
    };

    const pickProvinceAtScreen = (clientX: number, clientY: number): PreparedProvince | null => {
      if (cameraRef.current.zoom < 1.35) return null;
      const rect = canvas.getBoundingClientRect();
      const sx = clientX - rect.left;
      const sy = clientY - rect.top;
      const { mx, my } = screenToMap(sx, sy);
      if (my < 0 || my > MAP_H) return null;
      const lon = mapXToLon(mx);
      const lat = mapYToLat(my);
      return pickPreparedProvinceAt(lon, lat, provinceGrid);
    };

    // Pointer interaction (smooth pan, silky wheel zoom-to-cursor, click-select, hover)
    let isDragging = false;
    let pointerButton = 0;
    let downX = 0;
    let downY = 0;
    let lastX = 0;
    let lastY = 0;
    let lastDragMoveTs = 0;
    let lastHoverTs = 0;

    canvas.style.cursor = 'grab';

    const onPointerDown = (e: PointerEvent) => {
      if (e.button !== 0 && e.button !== 1 && e.button !== 2) return;
      isDragging = true;
      pointerButton = e.button;
      downX = e.clientX;
      downY = e.clientY;
      lastX = e.clientX;
      lastY = e.clientY;
      lastDragMoveTs = performance.now();
      tweenRef.current = null;
      if (hoveredIsoRef.current !== null || hoveredProvinceRef.current !== null) {
        hoveredIsoRef.current = null;
        hoveredProvinceRef.current = null;
        if (onHoverRef.current) onHoverRef.current(null);
      }
      const cam = cameraRef.current;
      cam.vx = 0;
      cam.vy = 0;
      cam.targetZoom = cam.zoom;
      cam.hasZoomAnchor = false;
      try {
        canvas.setPointerCapture(e.pointerId);
      } catch {
        // Ignore synthetic/non-capturable pointer events
      }
      canvas.style.cursor = 'grabbing';
    };

    const onPointerMove = (e: PointerEvent) => {
      if (isDragging) {
        const dx = e.clientX - lastX;
        const dy = e.clientY - lastY;
        lastX = e.clientX;
        lastY = e.clientY;
        lastDragMoveTs = performance.now();

        const cam = cameraRef.current;
        const eff = getEffectiveScale(cam.zoom);
        cam.cx -= dx / eff;
        cam.cy -= dy / eff;
        // Blend velocity smoothly for natural drag inertia
        cam.vx = cam.vx * 0.35 + (-dx / eff) * 0.55 * 0.65;
        cam.vy = cam.vy * 0.35 + (-dy / eff) * 0.55 * 0.65;
        clampCamera(cam);
        return;
      }

      const now = performance.now();
      if (now - lastHoverTs < 24) {
        if (hoveredIsoRef.current && onHoverRef.current) {
          onHoverRef.current(
            hoveredIsoRef.current,
            { x: e.clientX, y: e.clientY },
            hoveredProvinceRef.current?.name ?? null
          );
        }
        return;
      }
      lastHoverTs = now;

      const hit = pickCountryAtScreen(e.clientX, e.clientY);
      const prev = hoveredIsoRef.current;
      hoveredIsoRef.current = hit;
      const hitProv = hit ? pickProvinceAtScreen(e.clientX, e.clientY) : null;
      hoveredProvinceRef.current = hitProv;
      canvas.style.cursor = hit ? 'pointer' : 'grab';

      if (onHoverRef.current) {
        if (hit) {
          onHoverRef.current(hit, { x: e.clientX, y: e.clientY }, hitProv?.name ?? null);
        } else if (prev !== null) {
          onHoverRef.current(null);
        }
      }
    };

    const onPointerUp = (e: PointerEvent) => {
      if (!isDragging) return;
      isDragging = false;
      try {
        canvas.releasePointerCapture(e.pointerId);
      } catch {
        // Ignore if capture already lost
      }

      // If pointer rested before release, kill residual inertia cleanly
      if (performance.now() - lastDragMoveTs > 65) {
        cameraRef.current.vx = 0;
        cameraRef.current.vy = 0;
      }

      const moved = Math.hypot(e.clientX - downX, e.clientY - downY);
      if (pointerButton === 0 && moved < 6) {
        const hit = pickCountryAtScreen(e.clientX, e.clientY);
        if (hit) {
          onSelectRef.current(hit);
        }
      }
      canvas.style.cursor = hoveredIsoRef.current ? 'pointer' : 'grab';
    };

    const onPointerLeave = () => {
      if (!isDragging && (hoveredIsoRef.current !== null || hoveredProvinceRef.current !== null)) {
        hoveredIsoRef.current = null;
        hoveredProvinceRef.current = null;
        if (onHoverRef.current) onHoverRef.current(null);
      }
      if (!isDragging) canvas.style.cursor = 'grab';
    };

    const onWheel = (e: WheelEvent) => {
      e.preventDefault();
      tweenRef.current = null;
      if (hoveredIsoRef.current !== null || hoveredProvinceRef.current !== null) {
        hoveredIsoRef.current = null;
        hoveredProvinceRef.current = null;
        if (onHoverRef.current) onHoverRef.current(null);
      }
      const rect = canvas.getBoundingClientRect();
      const sx = e.clientX - rect.left;
      const sy = e.clientY - rect.top;

      let deltaY = e.deltaY;
      if (e.deltaMode === 1) deltaY *= 24;
      else if (e.deltaMode === 2) deltaY *= viewH;

      const cam = cameraRef.current;
      const factor = Math.exp(-deltaY * 0.00145);
      const nextTargetZoom = Math.max(1.0, Math.min(9.5, cam.targetZoom * factor));
      cam.targetZoom = nextTargetZoom;
      cam.zoomAnchorScreenX = sx;
      cam.zoomAnchorScreenY = sy;
      cam.hasZoomAnchor = true;

      if (graphicsRef.current.reducedAnimations) {
        const oldEff = getEffectiveScale(cam.zoom);
        const anchorX = cam.cx + (sx - viewW * 0.5) / oldEff;
        const anchorY = cam.cy + (sy - viewH * 0.5) / oldEff;
        cam.zoom = nextTargetZoom;
        const newEff = getEffectiveScale(cam.zoom);
        cam.cx = anchorX - (sx - viewW * 0.5) / newEff;
        cam.cy = anchorY - (sy - viewH * 0.5) / newEff;
        cam.hasZoomAnchor = false;
        clampCamera(cam);
      }
    };

    const onDoubleClick = (e: MouseEvent) => {
      const rect = canvas.getBoundingClientRect();
      const sx = e.clientX - rect.left;
      const sy = e.clientY - rect.top;
      const { mx, my } = screenToMap(sx, sy);
      const cam = cameraRef.current;
      const dx = shortestWrappedDx(cam.cx, mx);
      const endZoom = Math.min(8.0, cam.zoom * 1.75);
      tweenRef.current = {
        startCx: cam.cx,
        startCy: cam.cy,
        startZoom: cam.zoom,
        endCx: cam.cx + dx,
        endCy: Math.max(0, Math.min(MAP_H, my)),
        endZoom,
        startTime: performance.now(),
        duration: graphicsRef.current.reducedAnimations ? 180 : 420,
      };
      cam.targetZoom = endZoom;
      cam.hasZoomAnchor = false;
    };

    const onContextMenu = (e: MouseEvent) => {
      e.preventDefault();
    };

    // WASD / Arrow camera pan (authentic HOI4 map navigation)
    const onKeyDown = (e: KeyboardEvent) => {
      const tag = (e.target as HTMLElement | null)?.tagName;
      if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;
      const k = e.key.toLowerCase();
      if (['w', 'a', 's', 'd', 'arrowup', 'arrowdown', 'arrowleft', 'arrowright'].includes(k)) {
        keysHeldRef.current.add(k);
        tweenRef.current = null;
      }
    };

    const onKeyUp = (e: KeyboardEvent) => {
      keysHeldRef.current.delete(e.key.toLowerCase());
    };

    canvas.addEventListener('pointerdown', onPointerDown);
    canvas.addEventListener('pointermove', onPointerMove);
    canvas.addEventListener('pointerup', onPointerUp);
    canvas.addEventListener('pointerleave', onPointerLeave);
    canvas.addEventListener('wheel', onWheel, { passive: false });
    canvas.addEventListener('dblclick', onDoubleClick);
    canvas.addEventListener('contextmenu', onContextMenu);
    window.addEventListener('keydown', onKeyDown);
    window.addEventListener('keyup', onKeyUp);

    const resizeObserver = new ResizeObserver((entries) => {
      const entry = entries[0];
      if (!entry) return;
      resizeCanvas(entry.contentRect.width, entry.contentRect.height);
      clampCamera(cameraRef.current);
    });
    resizeObserver.observe(container);

    // Pre-build quick ISO lookup for countries
    const countryByIso = new Map<string, PreparedCountry>();
    for (let i = 0; i < countries.length; i++) {
      countryByIso.set(countries[i].isoNum, countries[i]);
    }

    // Pre-sorted label priority caches (eliminates per-frame [...countries].sort()!)
    let baseLabelOrder: PreparedCountry[] = [];
    let baseLabelBuiltForNations = false;
    const sortedLabels: PreparedCountry[] = [];
    let lastLabelSortKey = '';

    const rebuildBaseLabelOrder = (curNations: Record<string, Nation>) => {
      baseLabelOrder = [...countries].sort((a, b) => {
        const na = curNations[a.isoNum];
        const nb = curNations[b.isoNum];
        const sa = (na?.isMajor ? 1e6 : 0) + a.areaWeight * 100;
        const sb = (nb?.isMajor ? 1e6 : 0) + b.areaWeight * 100;
        return sb - sa;
      });
      baseLabelBuiltForNations = Object.keys(curNations).length > 0;
    };

    const ensureSortedLabels = (
      curNations: Record<string, Nation>,
      curPlayerIso: string,
      curSelectedIso: string | null,
      curHoveredIso: string | null
    ) => {
      if (!baseLabelBuiltForNations && Object.keys(curNations).length > 0) {
        rebuildBaseLabelOrder(curNations);
        lastLabelSortKey = '';
      } else if (baseLabelOrder.length === 0) {
        rebuildBaseLabelOrder(curNations);
        lastLabelSortKey = '';
      }

      const sortKey = `${curPlayerIso}|${curSelectedIso ?? ''}|${curHoveredIso ?? ''}`;
      if (sortKey === lastLabelSortKey && sortedLabels.length > 0) return;
      lastLabelSortKey = sortKey;

      sortedLabels.length = 0;
      const p1 = curHoveredIso ? countryByIso.get(curHoveredIso) : undefined;
      const p2 =
        curPlayerIso && curPlayerIso !== curHoveredIso
          ? countryByIso.get(curPlayerIso)
          : undefined;
      const p3 =
        curSelectedIso && curSelectedIso !== curHoveredIso && curSelectedIso !== curPlayerIso
          ? countryByIso.get(curSelectedIso)
          : undefined;

      if (p1) sortedLabels.push(p1);
      if (p2) sortedLabels.push(p2);
      if (p3) sortedLabels.push(p3);

      for (let i = 0; i < baseLabelOrder.length; i++) {
        const c = baseLabelOrder[i];
        if (c === p1 || c === p2 || c === p3) continue;
        sortedLabels.push(c);
      }
    };

    // Cached text width measurements & font strings (eliminates 100+ measureText calls/frame!)
    const textWidthCache = new Map<string, number>();
    const fontStringCache = new Map<number, string>();
    const regionFontStringCache = new Map<number, string>();

    // Reusable flat buffer for label collision boxes (zero tuple allocation per frame!)
    const MAX_PLACED_BOXES = 1024;
    const placedBoxes = new Float32Array(MAX_PLACED_BOXES * 4);

    // High-FPS render loop + rolling 500ms FPS meter
    let animId = 0;
    let lastFrameMs = performance.now();
    let fpsFrameCount = 0;
    let fpsWindowStart = lastFrameMs;

    const render = (nowMs: number) => {
      animId = requestAnimationFrame(render);
      const dt = Math.min(0.05, Math.max(0.0001, (nowMs - lastFrameMs) * 0.001));
      lastFrameMs = nowMs;
      const tSec = nowMs * 0.001;

      const gfx = graphicsRef.current;
      const isPerfMode = gfx.quality === 'performance';
      const isHighQuality = gfx.quality === 'high';
      const reducedAnim = gfx.reducedAnimations;

      // Rolling FPS measurement over 500ms windows
      const fpsCb = onFpsUpdateRef.current;
      if (gfx.showFps && fpsCb) {
        fpsFrameCount++;
        const elapsed = nowMs - fpsWindowStart;
        if (elapsed >= 500) {
          fpsCb(Math.round((fpsFrameCount * 1000) / elapsed));
          fpsFrameCount = 0;
          fpsWindowStart = nowMs;
        }
      } else {
        fpsFrameCount = 0;
        fpsWindowStart = nowMs;
      }

      const cam = cameraRef.current;

      // 1. Update tween / silky smooth wheel zoom / keyboard pan / frame-rate-independent inertia
      const tween = tweenRef.current;
      if (tween) {
        const rawT = Math.max(0, Math.min(1, (nowMs - tween.startTime) / tween.duration));
        const ease = 1 - Math.pow(1 - rawT, 3);
        cam.cx = tween.startCx + (tween.endCx - tween.startCx) * ease;
        cam.cy = tween.startCy + (tween.endCy - tween.startCy) * ease;
        cam.zoom = tween.startZoom + (tween.endZoom - tween.startZoom) * ease;
        cam.targetZoom = cam.zoom;
        cam.hasZoomAnchor = false;
        if (rawT >= 1) tweenRef.current = null;
      } else {
        // Silky exponential wheel zoom interpolation keeping cursor anchor exact
        const zoomDiff = cam.targetZoom - cam.zoom;
        if (Math.abs(zoomDiff) > 0.0008) {
          const oldEff = getEffectiveScale(cam.zoom);
          const anchorSx = cam.hasZoomAnchor ? cam.zoomAnchorScreenX : viewW * 0.5;
          const anchorSy = cam.hasZoomAnchor ? cam.zoomAnchorScreenY : viewH * 0.5;
          const anchorWorldX = cam.cx + (anchorSx - viewW * 0.5) / oldEff;
          const anchorWorldY = cam.cy + (anchorSy - viewH * 0.5) / oldEff;

          const lerpAlpha = 1 - Math.exp(-16 * dt);
          cam.zoom += zoomDiff * lerpAlpha;

          const newEff = getEffectiveScale(cam.zoom);
          cam.cx = anchorWorldX - (anchorSx - viewW * 0.5) / newEff;
          cam.cy = anchorWorldY - (anchorSy - viewH * 0.5) / newEff;
        } else if (cam.zoom !== cam.targetZoom) {
          const oldEff = getEffectiveScale(cam.zoom);
          const anchorSx = cam.hasZoomAnchor ? cam.zoomAnchorScreenX : viewW * 0.5;
          const anchorSy = cam.hasZoomAnchor ? cam.zoomAnchorScreenY : viewH * 0.5;
          const anchorWorldX = cam.cx + (anchorSx - viewW * 0.5) / oldEff;
          const anchorWorldY = cam.cy + (anchorSy - viewH * 0.5) / oldEff;

          cam.zoom = cam.targetZoom;
          const newEff = getEffectiveScale(cam.zoom);
          cam.cx = anchorWorldX - (anchorSx - viewW * 0.5) / newEff;
          cam.cy = anchorWorldY - (anchorSy - viewH * 0.5) / newEff;
          cam.hasZoomAnchor = false;
        }

        const keys = keysHeldRef.current;
        if (keys.size > 0) {
          const panSpeed = (920 / getEffectiveScale(cam.zoom)) * dt;
          if (keys.has('a') || keys.has('arrowleft')) cam.cx -= panSpeed;
          if (keys.has('d') || keys.has('arrowright')) cam.cx += panSpeed;
          if (keys.has('w') || keys.has('arrowup')) cam.cy -= panSpeed;
          if (keys.has('s') || keys.has('arrowdown')) cam.cy += panSpeed;
        } else if (!isDragging && (Math.abs(cam.vx) > 0.03 || Math.abs(cam.vy) > 0.03)) {
          const frameScale = dt * 60;
          cam.cx += cam.vx * frameScale;
          cam.cy += cam.vy * frameScale;
          const decay = Math.pow(0.88, frameScale);
          cam.vx *= decay;
          cam.vy *= decay;
          if (Math.abs(cam.vx) <= 0.03 && Math.abs(cam.vy) <= 0.03) {
            cam.vx = 0;
            cam.vy = 0;
          }
        }
      }
      clampCamera(cam);

      const eff = getEffectiveScale(cam.zoom);
      const halfViewW = viewW * 0.5;
      const halfViewH = viewH * 0.5;

      // Visible world coordinates
      const visLeft = cam.cx - halfViewW / eff;
      const visRight = cam.cx + halfViewW / eff;
      const visTop = cam.cy - halfViewH / eff;
      const visBottom = cam.cy + halfViewH / eff;

      // Clear & set DPR transform
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.fillStyle = HOI4_MAP_COLORS.oceanDeep;
      ctx.fillRect(0, 0, viewW, viewH);

      // Compute horizontal wrap tiles needed (handles seamless Pacific/Atlantic wrap)
      const tileStart = Math.floor(visLeft / MAP_W);
      const tileEnd = Math.floor(visRight / MAP_W);

      // 2. Source-rect cropped blit of baked HOI4 terrain + political wash + inner border bands
      // Only samples visible source pixels from the 4096x1930 composite per tile!
      const sy0 = Math.max(0, Math.floor(visTop) - 1);
      const sy1 = Math.min(MAP_H, Math.ceil(visBottom) + 1);
      const sh = sy1 - sy0;
      if (sh > 0) {
        const dy = (sy0 - cam.cy) * eff + halfViewH;
        const dh = sh * eff;
        ctx.imageSmoothingEnabled = true;
        ctx.imageSmoothingQuality = isPerfMode ? 'low' : 'medium';

        for (let tile = tileStart; tile <= tileEnd; tile++) {
          const tileOriginX = tile * MAP_W;
          const sx0 = Math.max(0, Math.floor(visLeft - tileOriginX) - 1);
          const sx1 = Math.min(MAP_W, Math.ceil(visRight - tileOriginX) + 1);
          const sw = sx1 - sx0;
          if (sw <= 0) continue;
          const dx = (tileOriginX + sx0 - cam.cx) * eff + halfViewW;
          const dw = sw * eff;
          ctx.drawImage(compCanvas, sx0, sy0, sw, sh, dx, dy, dw, dh);
        }
      }

      const isStationary =
        !isDragging &&
        !tweenRef.current &&
        keysHeldRef.current.size === 0 &&
        Math.abs(cam.vx) < 0.2 &&
        Math.abs(cam.vy) < 0.2 &&
        Math.abs(cam.targetZoom - cam.zoom) < 0.005;

      const camKey = `${cam.cx.toFixed(2)}|${cam.cy.toFixed(2)}|${cam.zoom.toFixed(4)}|${viewW}|${viewH}|${dpr}`;

      // 3. Refined HOI4 Regional & High-Zoom National Borders (zero per-frame Path2D tessellation!)
      // - Stationary (balanced/high): rasterize razor-sharp vector borders ONCE into borderOverlayCanvas, then blit!
      // - Moving or performance mode: cropped blit from pre-baked 4096px regionalBordersCanvas at 144 FPS!
      if (cam.zoom >= 1.35) {
        const regAlpha = Math.min(1, (cam.zoom - 1.35) / 0.85) * 0.44;
        if (isStationary && !isPerfMode) {
          const borderKey = `${camKey}|${gfx.quality}`;
          if (borderKey !== lastBorderCacheKey) {
            lastBorderCacheKey = borderKey;
            borderOverlayCtx.setTransform(1, 0, 0, 1, 0, 0);
            borderOverlayCtx.clearRect(0, 0, borderOverlayCanvas.width, borderOverlayCanvas.height);

            borderOverlayCtx.save();
            borderOverlayCtx.setTransform(dpr, 0, 0, dpr, 0, 0);
            borderOverlayCtx.translate(halfViewW, halfViewH);
            borderOverlayCtx.scale(eff, eff);
            borderOverlayCtx.translate(-cam.cx, -cam.cy);
            borderOverlayCtx.lineJoin = 'round';
            borderOverlayCtx.lineCap = 'round';

            // 3a. Individual per-province bbox-culled regional borders (never pulls in off-screen territories!)
            borderOverlayCtx.strokeStyle = `rgba(16, 20, 26, ${regAlpha.toFixed(3)})`;
            borderOverlayCtx.lineWidth = Math.max(0.32, Math.min(0.88, 0.82 / eff));

            for (let tile = tileStart - 1; tile <= tileEnd + 1; tile++) {
              const offsetX = tile * MAP_W;
              borderOverlayCtx.save();
              borderOverlayCtx.translate(offsetX, 0);
              for (let i = 0; i < provinces.length; i++) {
                const p = provinces[i];
                if (p.maxY < visTop || p.minY > visBottom) continue;
                if (p.maxX + offsetX < visLeft || p.minX + offsetX > visRight) continue;
                borderOverlayCtx.stroke(p.path);
              }
              borderOverlayCtx.restore();
            }

            // 3b. Crisp vector national frontiers ON TOP of regional borders in high quality when zoomed in
            if (isHighQuality && cam.zoom >= 2.2) {
              borderOverlayCtx.strokeStyle = 'rgba(13, 17, 22, 0.78)';
              borderOverlayCtx.lineWidth = Math.max(0.7, 1.25 / eff);
              for (let tile = tileStart - 1; tile <= tileEnd + 1; tile++) {
                const offsetX = tile * MAP_W;
                borderOverlayCtx.save();
                borderOverlayCtx.translate(offsetX, 0);
                for (let i = 0; i < countries.length; i++) {
                  const c = countries[i];
                  if (c.maxY < visTop || c.minY > visBottom) continue;
                  if (c.maxX + offsetX < visLeft || c.minX + offsetX > visRight) continue;
                  borderOverlayCtx.stroke(c.path);
                }
                borderOverlayCtx.restore();
              }
            }

            borderOverlayCtx.restore();
          }

          ctx.drawImage(borderOverlayCanvas, 0, 0, viewW, viewH);
        } else if (sh > 0) {
          // Ultra-fast cropped blit from pre-baked regionalBordersCanvas during pan/zoom/performance mode
          const dy = (sy0 - cam.cy) * eff + halfViewH;
          const dh = sh * eff;
          ctx.save();
          ctx.globalAlpha = Math.min(1, regAlpha / 0.54);
          for (let tile = tileStart; tile <= tileEnd; tile++) {
            const tileOriginX = tile * MAP_W;
            const sx0 = Math.max(0, Math.floor(visLeft - tileOriginX) - 1);
            const sx1 = Math.min(MAP_W, Math.ceil(visRight - tileOriginX) + 1);
            const sw = sx1 - sx0;
            if (sw <= 0) continue;
            const dx = (tileOriginX + sx0 - cam.cx) * eff + halfViewW;
            const dw = sw * eff;
            ctx.drawImage(regionalBordersCanvas, sx0, sy0, sw, sh, dx, dy, dw, dh);
          }
          ctx.restore();
        }
      }

      // 4. Cached Vector Highlights for Hovered Country, Hovered Region, Player, and Selected Countries
      const curPlayerIso = playerIsoRef.current;
      const curSelectedIso = selectedIsoRef.current;
      const curHoveredIso = hoveredIsoRef.current;
      const curHoveredProvince = hoveredProvinceRef.current;
      const curNations = nationsRef.current;

      const drawHighlightsTo = (targetCtx: CanvasRenderingContext2D, includeHover: boolean) => {
        const drawCountryHighlight = (
          iso: string | null,
          fillStyle: string | null,
          strokeStyle: string,
          strokePx: number,
          outerDarkPx = 0
        ) => {
          if (!iso) return;
          const c = countryByIso.get(iso);
          if (!c || c.maxY < visTop || c.minY > visBottom) return;

          targetCtx.lineJoin = 'round';
          targetCtx.lineCap = 'round';
          for (let tile = tileStart - 1; tile <= tileEnd + 1; tile++) {
            const offsetX = tile * MAP_W;
            if (c.maxX + offsetX < visLeft || c.minX + offsetX > visRight) {
              continue;
            }
            targetCtx.save();
            targetCtx.translate(offsetX, 0);
            if (fillStyle) {
              targetCtx.fillStyle = fillStyle;
              targetCtx.fill(c.path, 'evenodd');
            }
            if (outerDarkPx > 0) {
              targetCtx.strokeStyle = 'rgba(10, 14, 18, 0.72)';
              targetCtx.lineWidth = (strokePx + outerDarkPx) / eff;
              targetCtx.stroke(c.path);
            }
            targetCtx.strokeStyle = strokeStyle;
            targetCtx.lineWidth = strokePx / eff;
            targetCtx.stroke(c.path);
            targetCtx.restore();
          }
        };

        // Hovered country subtle warm parchment illumination
        if (includeHover && curHoveredIso && curHoveredIso !== curSelectedIso) {
          drawCountryHighlight(
            curHoveredIso,
            cam.zoom >= 2.2 ? 'rgba(238, 232, 214, 0.08)' : 'rgba(238, 232, 214, 0.14)',
            'rgba(235, 228, 208, 0.78)',
            1.45,
            1.2
          );
        }

        // Tactile brass/parchment hover highlight on hovered real-world region when zoomed in (zoom >= 2.2)
        if (includeHover && cam.zoom >= 2.2 && curHoveredProvince) {
          if (!(curHoveredProvince.maxY < visTop || curHoveredProvince.minY > visBottom)) {
            const vis = Math.min(1, 0.65 + ((cam.zoom - 2.2) / 0.8) * 0.35);
            targetCtx.lineJoin = 'round';
            targetCtx.lineCap = 'round';
            for (let tile = tileStart - 1; tile <= tileEnd + 1; tile++) {
              const offsetX = tile * MAP_W;
              if (curHoveredProvince.maxX + offsetX < visLeft || curHoveredProvince.minX + offsetX > visRight) {
                continue;
              }
              targetCtx.save();
              targetCtx.translate(offsetX, 0);
              targetCtx.fillStyle = `rgba(232, 206, 146, ${(0.22 * vis).toFixed(3)})`;
              targetCtx.fill(curHoveredProvince.path);
              targetCtx.strokeStyle = `rgba(14, 18, 24, ${(0.55 * vis).toFixed(3)})`;
              targetCtx.lineWidth = 2.2 / eff;
              targetCtx.stroke(curHoveredProvince.path);
              targetCtx.strokeStyle = `rgba(228, 196, 126, ${(0.88 * vis).toFixed(3)})`;
              targetCtx.lineWidth = 1.35 / eff;
              targetCtx.stroke(curHoveredProvince.path);
              targetCtx.restore();
            }
          }
        }

        // Player nation crisp warm antique-brass military border
        drawCountryHighlight(
          curPlayerIso,
          null,
          HOI4_MAP_COLORS.borderPlayer,
          2.15,
          2.0
        );

        // Selected foreign nation crisp ivory-gold border
        if (curSelectedIso && curSelectedIso !== curPlayerIso) {
          drawCountryHighlight(
            curSelectedIso,
            'rgba(235, 225, 195, 0.13)',
            HOI4_MAP_COLORS.borderSelected,
            2.1,
            1.8
          );
        }
      };

      if (isStationary) {
        const highlightKey = `${camKey}|${curPlayerIso}|${curSelectedIso ?? ''}|${curHoveredIso ?? ''}|${
          cam.zoom >= 2.2 ? (curHoveredProvince?.id ?? '') : ''
        }`;
        if (highlightKey !== lastHighlightCacheKey) {
          lastHighlightCacheKey = highlightKey;
          highlightOverlayCtx.setTransform(1, 0, 0, 1, 0, 0);
          highlightOverlayCtx.clearRect(0, 0, highlightOverlayCanvas.width, highlightOverlayCanvas.height);
          highlightOverlayCtx.save();
          highlightOverlayCtx.setTransform(dpr, 0, 0, dpr, 0, 0);
          highlightOverlayCtx.translate(halfViewW, halfViewH);
          highlightOverlayCtx.scale(eff, eff);
          highlightOverlayCtx.translate(-cam.cx, -cam.cy);
          drawHighlightsTo(highlightOverlayCtx, true);
          highlightOverlayCtx.restore();
        }
        ctx.drawImage(highlightOverlayCanvas, 0, 0, viewW, viewH);
      } else {
        ctx.save();
        ctx.translate(halfViewW, halfViewH);
        ctx.scale(eff, eff);
        ctx.translate(-cam.cx, -cam.cy);
        drawHighlightsTo(ctx, !isDragging && !isPerfMode);
        ctx.restore();
      }

      // 5. Subtle Military Logistics / Trade / Energy / War Routes (pre-projected cached arcs)
      const useDashedArcs = !isPerfMode && !reducedAnim;
      const showConvoyPips = !isPerfMode && !reducedAnim;

      const drawCachedArcs = (
        arcs: CachedMapArc[],
        strokeColor: string,
        dotColor: string,
        dash: number[],
        curveSign: number,
        lineW: number
      ) => {
        if (arcs.length === 0) return;
        ctx.strokeStyle = strokeColor;
        ctx.lineWidth = lineW;
        ctx.setLineDash(useDashedArcs ? dash : DASH_EMPTY);

        for (let a = 0; a < arcs.length; a++) {
          const arc = arcs[a];
          const sy1 = (arc.y1 - cam.cy) * eff + halfViewH;
          const sy2 = (arc.y2 - cam.cy) * eff + halfViewH;
          const minSy = sy1 < sy2 ? sy1 : sy2;
          const maxSy = sy1 > sy2 ? sy1 : sy2;
          if (maxSy < -80 || minSy > viewH + 80) continue;

          for (let tile = tileStart; tile <= tileEnd; tile++) {
            const tileOff = tile * MAP_W;
            const sx1 = (arc.x1 + tileOff - cam.cx) * eff + halfViewW;
            const sx2 = (arc.x2 + tileOff - cam.cx) * eff + halfViewW;
            const minSx = sx1 < sx2 ? sx1 : sx2;
            const maxSx = sx1 > sx2 ? sx1 : sx2;
            if (maxSx < -80 || minSx > viewW + 80) continue;

            const dist = Math.hypot(sx2 - sx1, sy2 - sy1);
            const lift = Math.min(72, dist * 0.16) * curveSign;
            const midX = (sx1 + sx2) * 0.5;
            const midY = (sy1 + sy2) * 0.5 - lift;

            if (useDashedArcs) {
              ctx.lineDashOffset = -tSec * arc.speed * 18;
            }
            ctx.beginPath();
            ctx.moveTo(sx1, sy1);
            ctx.quadraticCurveTo(midX, midY, sx2, sy2);
            ctx.stroke();

            if (showConvoyPips) {
              const u = (tSec * arc.speed + arc.phase) % 1;
              const inv = 1 - u;
              const px = inv * inv * sx1 + 2 * inv * u * midX + u * u * sx2;
              const py = inv * inv * sy1 + 2 * inv * u * midY + u * u * sy2;

              ctx.fillStyle = dotColor;
              ctx.beginPath();
              ctx.arc(px, py, lineW + 1.1, 0, Math.PI * 2);
              ctx.fill();
            }
          }
        }

        if (useDashedArcs) {
          ctx.setLineDash(DASH_EMPTY);
          ctx.lineDashOffset = 0;
        }
      };

      if (!inMenuRef.current) {
        drawCachedArcs(
          tradeArcsRef.current,
          'rgba(122, 160, 184, 0.42)',
          'rgba(176, 206, 224, 0.78)',
          DASH_TRADE,
          1,
          1.25
        );
        drawCachedArcs(
          energyArcsRef.current,
          'rgba(196, 155, 86, 0.54)',
          'rgba(226, 194, 128, 0.85)',
          DASH_ENERGY,
          1.35,
          1.45
        );
      }

      drawCachedArcs(
        warArcsRef.current,
        'rgba(184, 75, 75, 0.72)',
        'rgba(224, 118, 114, 0.92)',
        DASH_WAR,
        1.15,
        1.75
      );

      // 6 & 6b. HOI4 Serif Country & Regional Name Labels (cached to labelOverlayCanvas when stationary!)
      const drawLabelsTo = (targetCtx: CanvasRenderingContext2D) => {
        ensureSortedLabels(curNations, curPlayerIso, curSelectedIso, curHoveredIso);
        const upperMap = upperLabelMapRef.current;

        targetCtx.save();
        targetCtx.textAlign = 'center';
        targetCtx.textBaseline = 'middle';
        targetCtx.lineJoin = 'round';
        targetCtx.strokeStyle = HOI4_MAP_COLORS.labelStroke;

        let placedBoxCount = 0;
        let lastFontBucket = -1;

        for (let i = 0; i < sortedLabels.length; i++) {
          const c = sortedLabels[i];
          const nation = curNations[c.isoNum];
          if (!nation) continue;

          const sy = (c.labelY - cam.cy) * eff + halfViewH;
          if (sy < -40 || sy > viewH + 40) continue;

          const screenSpan = c.labelSpanX * eff;
          const isHighlighted =
            c.isoNum === curPlayerIso ||
            c.isoNum === curSelectedIso ||
            c.isoNum === curHoveredIso;
          const isImportant = nation.isMajor || isHighlighted;
          const minSpan = isHighlighted ? 18 : isImportant ? 28 : 48;
          if (screenSpan < minSpan) continue;

          let labelText = upperMap.get(c.isoNum);
          if (!labelText) {
            labelText = (SHORT_MAP_LABELS[c.isoNum] ?? nation.name).toUpperCase();
            upperMap.set(c.isoNum, labelText);
          }

          const rawFontSize = Math.sqrt(Math.max(1, c.areaWeight)) * eff * 1.15;
          const maxFitFont = (screenSpan * 0.84) / Math.max(3.5, labelText.length * 0.68);
          const fontSize = Math.max(8.5, Math.min(22, Math.min(rawFontSize, maxFitFont)));
          const fontBucket = Math.round(fontSize * 2); // 0.5px quantized bucket
          const bucketPx = fontBucket * 0.5;

          if (fontBucket !== lastFontBucket) {
            let fontStr = fontStringCache.get(fontBucket);
            if (!fontStr) {
              fontStr = `700 ${bucketPx.toFixed(1)}px Georgia, "Palatino Linotype", "Book Antiqua", serif`;
              fontStringCache.set(fontBucket, fontStr);
            }
            targetCtx.font = fontStr;
            lastFontBucket = fontBucket;
          }

          const widthKey = `${fontBucket}:${labelText}`;
          let measuredW = textWidthCache.get(widthKey);
          if (measuredW === undefined) {
            if (textWidthCache.size > 6000) textWidthCache.clear();
            measuredW = targetCtx.measureText(labelText).width;
            textWidthCache.set(widthKey, measuredW);
          }

          const halfW = measuredW * 0.5 + 4;
          const halfH = bucketPx * 0.58 + 3;
          const alpha = Math.max(0, Math.min(1, (screenSpan - minSpan) / 26));
          const labelAlpha = alpha * (isHighlighted ? 0.96 : 0.8);
          const strokeW = Math.max(2.3, bucketPx * 0.24);
          const fillCol = isHighlighted ? '#f4ebd0' : HOI4_MAP_COLORS.labelFill;

          for (let tile = tileStart; tile <= tileEnd; tile++) {
            const sx = (c.labelX + tile * MAP_W - cam.cx) * eff + halfViewW;
            if (sx < -180 || sx > viewW + 180) continue;

            const x0 = sx - halfW;
            const y0 = sy - halfH;
            const x1 = sx + halfW;
            const y1 = sy + halfH;

            // Skip colliding lower-priority labels at current zoom (zooming in reveals them cleanly!)
            if (!isHighlighted) {
              let collides = false;
              const endIdx = placedBoxCount * 4;
              for (let b = 0; b < endIdx; b += 4) {
                if (
                  x0 < placedBoxes[b + 2] &&
                  x1 > placedBoxes[b] &&
                  y0 < placedBoxes[b + 3] &&
                  y1 > placedBoxes[b + 1]
                ) {
                  collides = true;
                  break;
                }
              }
              if (collides) continue;
            }

            if (placedBoxCount < MAX_PLACED_BOXES) {
              const off = placedBoxCount * 4;
              placedBoxes[off] = x0;
              placedBoxes[off + 1] = y0;
              placedBoxes[off + 2] = x1;
              placedBoxes[off + 3] = y1;
              placedBoxCount++;
            }

            targetCtx.globalAlpha = labelAlpha;
            targetCtx.lineWidth = strokeW;
            targetCtx.strokeText(labelText, sx, sy);

            targetCtx.fillStyle = fillCol;
            targetCtx.fillText(labelText, sx, sy);
          }
        }
        targetCtx.restore();

        // 6b. Crisp HOI4 Regional Name Labels at medium/high zoom (zoom >= 3.0)
        // Shares placedBoxes collision buffer with country labels so regional names NEVER overlap country names!
        if (cam.zoom >= 3.0) {
          const regVis = Math.min(1, 0.62 + ((cam.zoom - 3.0) / 1.4) * 0.38);
          targetCtx.save();
          targetCtx.textAlign = 'center';
          targetCtx.textBaseline = 'middle';
          targetCtx.lineJoin = 'round';
          targetCtx.strokeStyle = 'rgba(11, 15, 20, 0.88)';

          let lastRegFontBucket = -1;

          const drawRegionLabel = (p: PreparedProvince, isHoveredReg: boolean) => {
            const sy = (p.labelY - cam.cy) * eff + halfViewH;
            if (sy < -28 || sy > viewH + 28) return;

            const screenSpan = p.labelSpanX * eff;
            const minRegSpan = isHoveredReg ? 14 : 20;
            if (screenSpan < minRegSpan) return;

            // Choose full uppercase name when it fits cleanly, otherwise compact cartographic abbreviation
            let labelText = p.upperName;
            const fullFit = (screenSpan * 1.1) / Math.max(3.5, labelText.length * 0.58);
            if (fullFit < 8.6 && p.shortUpperName !== p.upperName) {
              labelText = p.shortUpperName;
            }

            const rawSize = 7.2 + Math.sqrt(p.areaScore) * eff * 1.35;
            const maxFit = (screenSpan * 1.15) / Math.max(3.5, labelText.length * 0.58);
            const fontSize = Math.max(8.2, Math.min(12.5, Math.min(rawSize, maxFit)));
            if (!isHoveredReg && maxFit < 6.8 && screenSpan < 28) return;

            const fontBucket = Math.round(fontSize * 2);
            const bucketPx = fontBucket * 0.5;
            if (fontBucket !== lastRegFontBucket) {
              let fontStr = regionFontStringCache.get(fontBucket);
              if (!fontStr) {
                fontStr = `600 ${bucketPx.toFixed(1)}px Georgia, "Palatino Linotype", "Book Antiqua", serif`;
                regionFontStringCache.set(fontBucket, fontStr);
              }
              targetCtx.font = fontStr;
              lastRegFontBucket = fontBucket;
            }

            const widthKey = `R${fontBucket}:${labelText}`;
            let measuredW = textWidthCache.get(widthKey);
            if (measuredW === undefined) {
              if (textWidthCache.size > 8000) textWidthCache.clear();
              measuredW = targetCtx.measureText(labelText).width;
              textWidthCache.set(widthKey, measuredW);
            }

            const halfW = measuredW * 0.5 + 3;
            const halfH = bucketPx * 0.58 + 2;
            const spanFade = Math.max(0.45, Math.min(1, (screenSpan - minRegSpan) / 14));
            const alpha = (isHoveredReg ? 0.98 : 0.84 * spanFade) * regVis;
            const strokeW = Math.max(1.9, bucketPx * 0.23);
            const fillCol = isHoveredReg ? '#f8ebc2' : '#ddd4bc';

            for (let tile = tileStart; tile <= tileEnd; tile++) {
              const sx = (p.labelX + tile * MAP_W - cam.cx) * eff + halfViewW;
              if (sx < -140 || sx > viewW + 140) continue;

              const x0 = sx - halfW;
              const y0 = sy - halfH;
              const x1 = sx + halfW;
              const y1 = sy + halfH;

              let collides = false;
              const endIdx = placedBoxCount * 4;
              for (let b = 0; b < endIdx; b += 4) {
                if (
                  x0 < placedBoxes[b + 2] &&
                  x1 > placedBoxes[b] &&
                  y0 < placedBoxes[b + 3] &&
                  y1 > placedBoxes[b + 1]
                ) {
                  collides = true;
                  break;
                }
              }
              if (collides) continue;

              if (placedBoxCount < MAX_PLACED_BOXES) {
                const off = placedBoxCount * 4;
                placedBoxes[off] = x0;
                placedBoxes[off + 1] = y0;
                placedBoxes[off + 2] = x1;
                placedBoxes[off + 3] = y1;
                placedBoxCount++;
              }

              targetCtx.globalAlpha = alpha;
              targetCtx.lineWidth = strokeW;
              targetCtx.strokeText(labelText, sx, sy);
              targetCtx.fillStyle = fillCol;
              targetCtx.fillText(labelText, sx, sy);
            }
          };

          // Give hovered region top priority among regional labels
          if (curHoveredProvince) {
            drawRegionLabel(curHoveredProvince, true);
          }

          // Per-province bbox culling (provinces already sorted largest-first!)
          for (let pIdx = 0; pIdx < provinces.length; pIdx++) {
            const p = provinces[pIdx];
            if (p === curHoveredProvince) continue;
            if (p.maxY < visTop || p.minY > visBottom) continue;
            drawRegionLabel(p, false);
          }

          targetCtx.restore();
        }
      };

      if (isStationary) {
        const labelKey = `${camKey}|${curPlayerIso}|${curSelectedIso ?? ''}|${curHoveredIso ?? ''}|${
          cam.zoom >= 3.0 ? (curHoveredProvince?.id ?? '') : ''
        }|${upperLabelMapRef.current.size}`;
        if (labelKey !== lastLabelCacheKey) {
          lastLabelCacheKey = labelKey;
          labelOverlayCtx.setTransform(1, 0, 0, 1, 0, 0);
          labelOverlayCtx.clearRect(0, 0, labelOverlayCanvas.width, labelOverlayCanvas.height);
          labelOverlayCtx.save();
          labelOverlayCtx.setTransform(dpr, 0, 0, dpr, 0, 0);
          drawLabelsTo(labelOverlayCtx);
          labelOverlayCtx.restore();
        }
        ctx.drawImage(labelOverlayCanvas, 0, 0, viewW, viewH);
      } else {
        drawLabelsTo(ctx);
      }

      // 7. Tactical Map Icons: Conflict Rings, Cached Unrest Markers, Capital Stars & Power Plants
      // Conflict beacons
      const warBeacons = warBeaconsRef.current;
      if (warBeacons.length > 0) {
        const warPulse = reducedAnim ? 0.35 : 0.5 + 0.5 * Math.sin(tSec * 4.2);
        const warRingStyle = `rgba(194, 78, 78, ${0.42 + warPulse * 0.45})`;
        const warRingR = reducedAnim ? 10 : 8 + warPulse * 6;

        for (let i = 0; i < warBeacons.length; i++) {
          const b = warBeacons[i];
          const sy = (b.my - cam.cy) * eff + halfViewH;
          if (sy < -40 || sy > viewH + 40) continue;

          for (let tile = tileStart; tile <= tileEnd; tile++) {
            const sx = (b.mx + tile * MAP_W - cam.cx) * eff + halfViewW;
            if (sx < -40 || sx > viewW + 40) continue;

            ctx.strokeStyle = warRingStyle;
            ctx.lineWidth = 1.8;
            ctx.beginPath();
            ctx.arc(sx, sy, warRingR, 0, Math.PI * 2);
            ctx.stroke();

            ctx.fillStyle = '#a83c3c';
            ctx.strokeStyle = '#14171c';
            ctx.lineWidth = 1.4;
            ctx.beginPath();
            ctx.arc(sx, sy, 4, 0, Math.PI * 2);
            ctx.fill();
            ctx.stroke();
          }
        }
      }

      // Unrest warning markers (cached list, zero Object.values iteration per frame!)
      const unrestMarkers = unrestMarkersRef.current;
      if (unrestMarkers.length > 0) {
        const unrestPulse = reducedAnim ? 0.35 : 0.5 + 0.5 * Math.sin(tSec * 3.0);
        ctx.strokeStyle = `rgba(196, 147, 74, ${0.38 + unrestPulse * 0.42})`;
        ctx.lineWidth = 1.5;
        const unrestR = reducedAnim ? 7.5 : 6 + unrestPulse * 4;

        for (let i = 0; i < unrestMarkers.length; i++) {
          const m = unrestMarkers[i];
          const sy = (m.my - cam.cy) * eff + halfViewH;
          if (sy < -40 || sy > viewH + 40) continue;

          for (let tile = tileStart; tile <= tileEnd; tile++) {
            const sx = (m.mx + tile * MAP_W - cam.cx) * eff + halfViewW;
            if (sx < -40 || sx > viewW + 40) continue;

            ctx.beginPath();
            ctx.arc(sx, sy, unrestR, 0, Math.PI * 2);
            ctx.stroke();
          }
        }
      }

      // Player capital star & tactical power plant icons when zoomed in
      const playerCap = playerCapitalRef.current;
      if (playerCap) {
        const capSy = (playerCap.my - cam.cy) * eff + halfViewH;
        if (capSy >= -40 && capSy <= viewH + 40) {
          for (let tile = tileStart; tile <= tileEnd; tile++) {
            const sx = (playerCap.mx + tile * MAP_W - cam.cx) * eff + halfViewW;
            if (sx < -40 || sx > viewW + 40) continue;

            ctx.fillStyle = 'rgba(18, 22, 28, 0.78)';
            ctx.strokeStyle = HOI4_MAP_COLORS.capitalGold;
            ctx.lineWidth = 1.3;
            ctx.beginPath();
            ctx.arc(sx, capSy, 6.2, 0, Math.PI * 2);
            ctx.fill();
            ctx.stroke();

            ctx.fillStyle = HOI4_MAP_COLORS.capitalGold;
            drawStar(ctx, sx, capSy, 4.4, 1.9);
            ctx.fill();
          }
        }

        // Show compact military-style power plant pips when zoomed into homeland
        if (!inMenuRef.current && cam.zoom >= 2.15) {
          const plants = plantMarkersRef.current;
          for (let i = 0; i < plants.length; i++) {
            const pm = plants[i];
            const sy = (pm.my - cam.cy) * eff + halfViewH;
            if (sy < -40 || sy > viewH + 40) continue;

            for (let tile = tileStart; tile <= tileEnd; tile++) {
              const sx = (pm.mx + tile * MAP_W - cam.cx) * eff + halfViewW;
              if (sx < -40 || sx > viewW + 40) continue;

              ctx.fillStyle = 'rgba(17, 21, 26, 0.86)';
              ctx.strokeStyle = pm.strokeColor;
              ctx.lineWidth = 1.5;
              ctx.beginPath();
              ctx.arc(sx, sy, 4.2, 0, Math.PI * 2);
              ctx.fill();
              ctx.stroke();

              ctx.fillStyle = pm.dotColor;
              ctx.beginPath();
              ctx.arc(sx, sy, 1.6, 0, Math.PI * 2);
              ctx.fill();
            }
          }
        }
      }

      // Selected foreign nation capital pip
      const selCap = selectedCapitalRef.current;
      if (selCap) {
        const selSy = (selCap.my - cam.cy) * eff + halfViewH;
        if (selSy >= -40 && selSy <= viewH + 40) {
          for (let tile = tileStart; tile <= tileEnd; tile++) {
            const sx = (selCap.mx + tile * MAP_W - cam.cx) * eff + halfViewW;
            if (sx < -40 || sx > viewW + 40) continue;

            ctx.fillStyle = 'rgba(16, 20, 25, 0.85)';
            ctx.strokeStyle = HOI4_MAP_COLORS.borderSelected;
            ctx.lineWidth = 1.4;
            ctx.beginPath();
            ctx.arc(sx, selSy, 4.8, 0, Math.PI * 2);
            ctx.fill();
            ctx.stroke();

            ctx.fillStyle = HOI4_MAP_COLORS.borderSelected;
            ctx.beginPath();
            ctx.arc(sx, selSy, 1.8, 0, Math.PI * 2);
            ctx.fill();
          }
        }
      }

      // 8. Cached War-Room Corner Vignette (skipped in performance mode for max FPS)
      if (!isPerfMode && vignetteGradient) {
        ctx.fillStyle = vignetteGradient;
        ctx.fillRect(0, 0, viewW, viewH);
      }
    };

    render(performance.now());

    return () => {
      cancelAnimationFrame(animId);
      resizeObserver.disconnect();
      canvas.removeEventListener('pointerdown', onPointerDown);
      canvas.removeEventListener('pointermove', onPointerMove);
      canvas.removeEventListener('pointerup', onPointerUp);
      canvas.removeEventListener('pointerleave', onPointerLeave);
      canvas.removeEventListener('wheel', onWheel);
      canvas.removeEventListener('dblclick', onDoubleClick);
      canvas.removeEventListener('contextmenu', onContextMenu);
      window.removeEventListener('keydown', onKeyDown);
      window.removeEventListener('keyup', onKeyUp);
      applyDprResizeRef.current = () => {};
      compositeCanvasRef.current = null;
      borderOverlayCanvas.width = 0;
      borderOverlayCanvas.height = 0;
      highlightOverlayCanvas.width = 0;
      highlightOverlayCanvas.height = 0;
      labelOverlayCanvas.width = 0;
      labelOverlayCanvas.height = 0;
    };
  }, []);

  return (
    <div
      ref={containerRef}
      className="globe-container hoi4-map-container"
      style={{
        width: '100%',
        height: '100%',
        position: 'relative',
        overflow: 'hidden',
        touchAction: 'none',
      }}
    >
      <canvas
        ref={canvasRef}
        style={{
          display: 'block',
          width: '100%',
          height: '100%',
        }}
      />
    </div>
  );
});

export default WorldMapHOI4;
