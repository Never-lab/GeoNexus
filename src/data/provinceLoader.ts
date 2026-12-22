import admin1 from './admin1.json';

export type GeoBBox = [minLon: number, minLat: number, maxLon: number, maxLat: number];

export interface MapProvince {
  id: string;
  name: string;
  iso2: string;
  rings: number[][][];
  /** Precomputed geographic bounding box [minLon, minLat, maxLon, maxLat]. */
  bbox?: GeoBBox;
  /** Precomputed visual anchor [lon, lat] guaranteed inside the primary landmass ring. */
  center?: [number, number];
  /** Approximate geographic area of the primary landmass ring (deg^2) for label sizing. */
  areaDeg2?: number;
}

interface RawAdmin1File {
  source: string;
  provinces: Array<{
    id: string;
    name: string;
    iso2: string;
    rings: number[][][];
  }>;
}

const GRID_STEP = 4; // 4 deg x 4 deg spatial grid cells
const GRID_COLS = Math.ceil(360 / GRID_STEP); // 90
const GRID_ROWS = Math.ceil(180 / GRID_STEP); // 45

let cachedProvinces: MapProvince[] | null = null;
let cachedByCountry: Map<string, MapProvince[]> | null = null;
let cachedCountryBBoxes: Map<string, GeoBBox> | null = null;
let cachedSpatialGrid: Array<MapProvince[] | null> | null = null;

function pointInLonLatRing(lon: number, lat: number, ring: number[][]): boolean {
  let inside = false;
  for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
    const xi = ring[i][0];
    const yi = ring[i][1];
    const xj = ring[j][0];
    const yj = ring[j][1];
    if (yi > lat !== yj > lat && lon < ((xj - xi) * (lat - yi)) / (yj - yi + 1e-12) + xi) {
      inside = !inside;
    }
  }
  return inside;
}

/**
 * Compute area-weighted polygon centroid, falling back to the widest horizontal
 * chord interior point for crescent/concave regions (e.g. Liguria, Puglia, Calabria).
 */
function computeVisualAnchor(
  ring: number[][],
  minLon: number,
  minLat: number,
  maxLon: number,
  maxLat: number
): { center: [number, number]; area: number } {
  const n = ring.length;
  let twiceArea = 0;
  let cx = 0;
  let cy = 0;
  for (let i = 0; i < n; i++) {
    const [x1, y1] = ring[i];
    const [x2, y2] = ring[(i + 1) % n];
    const cross = x1 * y2 - x2 * y1;
    twiceArea += cross;
    cx += (x1 + x2) * cross;
    cy += (y1 + y2) * cross;
  }
  const absArea = Math.abs(twiceArea) * 0.5;
  if (absArea > 1e-8) {
    const px = cx / (3 * twiceArea);
    const py = cy / (3 * twiceArea);
    if (pointInLonLatRing(px, py, ring)) {
      return { center: [px, py], area: absArea };
    }
  }

  // Fallback for concave/crescent regions: sample 7 horizontal scanlines & pick midpoint of longest interior chord
  let bestSpan = -1;
  let bestPt: [number, number] = [(minLon + maxLon) * 0.5, (minLat + maxLat) * 0.5];
  const samples = 7;
  for (let s = 1; s <= samples; s++) {
    const lat = minLat + ((maxLat - minLat) * s) / (samples + 1);
    const xs: number[] = [];
    for (let i = 0, j = n - 1; i < n; j = i++) {
      const [x1, y1] = ring[i];
      const [x2, y2] = ring[j];
      if ((y1 > lat) !== (y2 > lat)) {
        xs.push(x1 + ((lat - y1) * (x2 - x1)) / (y2 - y1));
      }
    }
    xs.sort((a, b) => a - b);
    for (let k = 0; k + 1 < xs.length; k += 2) {
      const span = xs[k + 1] - xs[k];
      if (span > bestSpan) {
        bestSpan = span;
        bestPt = [(xs[k] + xs[k + 1]) * 0.5, lat];
      }
    }
  }
  return { center: bestPt, area: absArea };
}

function unwrapSimpleRingLon(ring: number[][]): number[][] {
  if (ring.length === 0) return ring;
  let prevLon = ring[0][0];
  let wraps = false;
  for (let i = 1; i < ring.length; i++) {
    if (Math.abs(ring[i][0] - prevLon) > 180) {
      wraps = true;
      break;
    }
    prevLon = ring[i][0];
  }
  if (!wraps) return ring;
  const out: number[][] = [[ring[0][0], ring[0][1]]];
  prevLon = ring[0][0];
  for (let i = 1; i < ring.length; i++) {
    let lon = ring[i][0];
    while (lon - prevLon > 180) lon -= 360;
    while (lon - prevLon < -180) lon += 360;
    out.push([lon, ring[i][1]]);
    prevLon = lon;
  }
  return out;
}

function hydrateIndex(): void {
  if (cachedProvinces) return;
  const raw = (admin1 as RawAdmin1File).provinces;
  const provinces: MapProvince[] = new Array(raw.length);
  const byCountry = new Map<string, MapProvince[]>();
  const countryBBoxes = new Map<string, GeoBBox>();
  const grid: Array<MapProvince[] | null> = new Array(GRID_COLS * GRID_ROWS).fill(null);

  for (let idx = 0; idx < raw.length; idx++) {
    const p = raw[idx];
    let minLon = Infinity;
    let minLat = Infinity;
    let maxLon = -Infinity;
    let maxLat = -Infinity;

    let bestRingArea = -1;
    let bestCenter: [number, number] = [0, 0];

    for (let rIdx = 0; rIdx < p.rings.length; rIdx++) {
      const ring = p.rings[rIdx];
      let rMinLon = Infinity;
      let rMinLat = Infinity;
      let rMaxLon = -Infinity;
      let rMaxLat = -Infinity;
      for (let i = 0; i < ring.length; i++) {
        const lon = ring[i][0];
        const lat = ring[i][1];
        if (lon < rMinLon) rMinLon = lon;
        if (lon > rMaxLon) rMaxLon = lon;
        if (lat < rMinLat) rMinLat = lat;
        if (lat > rMaxLat) rMaxLat = lat;
      }
      if (rMinLon < minLon) minLon = rMinLon;
      if (rMaxLon > maxLon) maxLon = rMaxLon;
      if (rMinLat < minLat) minLat = rMinLat;
      if (rMaxLat > maxLat) maxLat = rMaxLat;

      const unwrapped = unwrapSimpleRingLon(ring);
      const { center, area } = computeVisualAnchor(unwrapped, rMinLon, rMinLat, rMaxLon, rMaxLat);
      if (area > bestRingArea) {
        bestRingArea = area;
        // Normalize anchor lon into [-180, 180]
        let anchorLon = center[0];
        while (anchorLon > 180) anchorLon -= 360;
        while (anchorLon < -180) anchorLon += 360;
        bestCenter = [anchorLon, center[1]];
      }
    }

    const bbox: GeoBBox = [minLon, minLat, maxLon, maxLat];
    const enriched: MapProvince = {
      id: p.id,
      name: p.name,
      iso2: p.iso2,
      rings: p.rings,
      bbox,
      center: bestCenter,
      areaDeg2: Math.max(0, bestRingArea),
    };
    provinces[idx] = enriched;

    let countryList = byCountry.get(p.iso2);
    if (!countryList) {
      countryList = [];
      byCountry.set(p.iso2, countryList);
    }
    countryList.push(enriched);

    const cBox = countryBBoxes.get(p.iso2);
    if (!cBox) {
      countryBBoxes.set(p.iso2, [minLon, minLat, maxLon, maxLat]);
    } else {
      if (minLon < cBox[0]) cBox[0] = minLon;
      if (minLat < cBox[1]) cBox[1] = minLat;
      if (maxLon > cBox[2]) cBox[2] = maxLon;
      if (maxLat > cBox[3]) cBox[3] = maxLat;
    }

    // Insert into 4x4 spatial grid (skipping antimeridian wrap edge by checking lon span)
    const r0 = Math.max(0, Math.min(GRID_ROWS - 1, Math.floor((minLat + 90) / GRID_STEP)));
    const r1 = Math.max(0, Math.min(GRID_ROWS - 1, Math.floor((maxLat + 90) / GRID_STEP)));
    if (maxLon - minLon <= 180) {
      const c0 = Math.max(0, Math.min(GRID_COLS - 1, Math.floor((minLon + 180) / GRID_STEP)));
      const c1 = Math.max(0, Math.min(GRID_COLS - 1, Math.floor((maxLon + 180) / GRID_STEP)));
      for (let r = r0; r <= r1; r++) {
        const rowOff = r * GRID_COLS;
        for (let c = c0; c <= c1; c++) {
          let cell = grid[rowOff + c];
          if (!cell) {
            cell = [];
            grid[rowOff + c] = cell;
          }
          cell.push(enriched);
        }
      }
    } else {
      // Antimeridian-crossing region: insert into edge columns for all latitude rows
      for (let r = r0; r <= r1; r++) {
        const rowOff = r * GRID_COLS;
        for (let c = 0; c < GRID_COLS; c++) {
          const cellLonMin = c * GRID_STEP - 180;
          const cellLonMax = cellLonMin + GRID_STEP;
          if (cellLonMax >= maxLon || cellLonMin <= minLon) {
            let cell = grid[rowOff + c];
            if (!cell) {
              cell = [];
              grid[rowOff + c] = cell;
            }
            cell.push(enriched);
          }
        }
      }
    }
  }

  cachedProvinces = provinces;
  cachedByCountry = byCountry;
  cachedCountryBBoxes = countryBBoxes;
  cachedSpatialGrid = grid;
}

/** Natural Earth 10m admin-1 real-world regions, dissolved and spatially indexed for the strategic map. */
export function loadMapProvinces(): MapProvince[] {
  hydrateIndex();
  return cachedProvinces!;
}

/** O(1) lookup of real-world regions grouped by ISO-2 country code. */
export function getProvincesByCountry(): Map<string, MapProvince[]> {
  hydrateIndex();
  return cachedByCountry!;
}

/** Precomputed per-country bounding boxes [minLon, minLat, maxLon, maxLat]. */
export function getCountryProvinceBBoxes(): Map<string, GeoBBox> {
  hydrateIndex();
  return cachedCountryBBoxes!;
}

function pointInMapProvince(lon: number, lat: number, province: MapProvince): boolean {
  const bbox = province.bbox;
  if (bbox) {
    if (lat < bbox[1] || lat > bbox[3]) return false;
    if (bbox[2] - bbox[0] <= 180 && (lon < bbox[0] || lon > bbox[2])) return false;
  }
  for (let i = 0; i < province.rings.length; i++) {
    const ring = unwrapSimpleRingLon(province.rings[i]);
    if (
      pointInLonLatRing(lon, lat, ring) ||
      pointInLonLatRing(lon + 360, lat, ring) ||
      pointInLonLatRing(lon - 360, lat, ring)
    ) {
      return true;
    }
  }
  return false;
}

/**
 * O(1) spatially indexed region hit-test using 4x4 deg buckets (or per-country bbox when iso2Hint is given).
 */
export function findProvinceAt(lon: number, lat: number, iso2Hint?: string): MapProvince | null {
  hydrateIndex();
  if (lat < -90 || lat > 90) return null;
  let normLon = lon;
  while (normLon > 180) normLon -= 360;
  while (normLon < -180) normLon += 360;

  if (iso2Hint) {
    const cBox = cachedCountryBBoxes!.get(iso2Hint);
    const list = cachedByCountry!.get(iso2Hint);
    if (cBox && list) {
      if (lat >= cBox[1] && lat <= cBox[3]) {
        for (let i = 0; i < list.length; i++) {
          if (pointInMapProvince(normLon, lat, list[i])) return list[i];
        }
      }
    }
  }

  const col = Math.max(0, Math.min(GRID_COLS - 1, Math.floor((normLon + 180) / GRID_STEP)));
  const row = Math.max(0, Math.min(GRID_ROWS - 1, Math.floor((lat + 90) / GRID_STEP)));
  const cell = cachedSpatialGrid![row * GRID_COLS + col];
  if (!cell) return null;

  for (let i = 0; i < cell.length; i++) {
    if (pointInMapProvince(normLon, lat, cell[i])) return cell[i];
  }
  return null;
}
