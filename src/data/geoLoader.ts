import { feature } from 'topojson-client';
import countriesAtlas from 'world-atlas/countries-110m.json';
import countriesAtlas50m from 'world-atlas/countries-50m.json';

export interface GeoCountryFeature {
  isoNum: string; // 3-digit zero-padded string e.g. '380'
  englishName: string;
  polygons: number[][][][]; // MultiPolygon normalized: array of polygons, each polygon is array of rings, each ring is [lon, lat][]
  centroid: [number, number]; // [lat, lon] of largest ring
  areaWeight?: number; // Approximate area weight of largest landmass (for map label sizing)
}

interface RawGeoFeature {
  id?: string | number | null;
  properties?: {
    name?: string;
    [key: string]: unknown;
  };
  geometry?: {
    type?: string;
    coordinates?: unknown;
  } | null;
}

let cachedFeatures: GeoCountryFeature[] | null = null;
let cachedDetailedFeatures: GeoCountryFeature[] | null = null;

// Map the 5 Natural Earth 50m features without ISO numeric IDs so there are zero ocean holes
const NO_ID_FALLBACK: Record<string, string> = {
  Somaliland: '706', // Somalia
  'N. Cyprus': '196', // Cyprus
  'Siachen Glacier': '356', // India
  Kosovo: 'XKX', // Neutral territory in Balkans
  'Indian Ocean Ter.': 'IOT', // Neutral minor islands
};

function normalizeLon(lon: number): number {
  const wrapped = ((((lon + 180) % 360) + 360) % 360) - 180;
  return wrapped === -180 && lon > 0 ? 180 : wrapped;
}

function unwrapRing(ring: number[][]): number[][] {
  if (ring.length === 0) return [];
  const unwrapped: number[][] = [];
  let prevLon = ring[0][0];
  unwrapped.push([prevLon, ring[0][1]]);

  for (let i = 1; i < ring.length; i++) {
    let lon = ring[i][0];
    const lat = ring[i][1];
    while (lon - prevLon > 180) lon -= 360;
    while (lon - prevLon < -180) lon += 360;
    unwrapped.push([lon, lat]);
    prevLon = lon;
  }

  return unwrapped;
}

function computeRingMetrics(ring: number[][]): {
  areaWeight: number;
  vertexCount: number;
  centroid: [number, number];
} {
  const pts = unwrapRing(ring);
  const n = pts.length;
  if (n === 0) {
    return { areaWeight: 0, vertexCount: 0, centroid: [0, 0] };
  }

  let latSum = 0;
  let lonSum = 0;
  for (let i = 0; i < n; i++) {
    lonSum += pts[i][0];
    latSum += pts[i][1];
  }
  const meanLon = lonSum / n;
  const meanLat = latSum / n;

  // Shoelace signed area and polygon centroid in unwrapped (lon, lat) space
  let twiceArea = 0;
  let cxAcc = 0;
  let cyAcc = 0;

  for (let i = 0; i < n; i++) {
    const [x0, y0] = pts[i];
    const [x1, y1] = pts[(i + 1) % n];
    const cross = x0 * y1 - x1 * y0;
    twiceArea += cross;
    cxAcc += (x0 + x1) * cross;
    cyAcc += (y0 + y1) * cross;
  }

  const area = Math.abs(twiceArea) * 0.5;
  const cosLat = Math.max(0.15, Math.cos((meanLat * Math.PI) / 180));
  const areaWeight = area * cosLat;

  let centerLon = meanLon;
  let centerLat = meanLat;

  if (Math.abs(twiceArea) > 1e-6) {
    const candidateLon = cxAcc / (3 * twiceArea);
    const candidateLat = cyAcc / (3 * twiceArea);
    if (Number.isFinite(candidateLon) && Number.isFinite(candidateLat)) {
      centerLon = candidateLon;
      centerLat = candidateLat;
    }
  }

  const clampedLat = Math.max(-85, Math.min(85, centerLat));
  const wrappedLon = normalizeLon(centerLon);

  return {
    areaWeight,
    vertexCount: n,
    centroid: [Number(clampedLat.toFixed(3)), Number(wrappedLon.toFixed(3))],
  };
}

function computeLargestRingInfo(polygons: number[][][][]): {
  centroid: [number, number];
  areaWeight: number;
} {
  let bestAreaWeight = -1;
  let bestVertexCount = -1;
  let bestCentroid: [number, number] = [0, 0];

  for (const polygon of polygons) {
    const outerRing = polygon[0];
    if (!outerRing || outerRing.length < 3) continue;
    const metrics = computeRingMetrics(outerRing);
    if (
      metrics.areaWeight > bestAreaWeight ||
      (Math.abs(metrics.areaWeight - bestAreaWeight) < 1e-6 && metrics.vertexCount > bestVertexCount)
    ) {
      bestAreaWeight = metrics.areaWeight;
      bestVertexCount = metrics.vertexCount;
      bestCentroid = metrics.centroid;
    }
  }

  return {
    centroid: bestCentroid,
    areaWeight: Math.max(0, bestAreaWeight),
  };
}

function parseAtlas(topo: unknown, includeUnmappedTerritories: boolean): GeoCountryFeature[] {
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const atlas = topo as any;
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const fc = feature(atlas, atlas.objects.countries) as any;
  const rawFeatures: RawGeoFeature[] = Array.isArray(fc?.features) ? fc.features : [];

  const byIso = new Map<string, { englishName: string; polygons: number[][][][] }>();

  for (const f of rawFeatures) {
    const rawName =
      typeof f.properties?.name === 'string' && f.properties.name.trim().length > 0
        ? f.properties.name.trim()
        : '';

    let isoNum = '';
    if (f.id !== undefined && f.id !== null && String(f.id).trim().length > 0) {
      const padded = String(f.id).trim().padStart(3, '0');
      if (/^\d{3}$/.test(padded)) {
        isoNum = padded;
      }
    }

    if (!isoNum) {
      if (includeUnmappedTerritories && rawName && NO_ID_FALLBACK[rawName]) {
        isoNum = NO_ID_FALLBACK[rawName];
      } else {
        continue;
      }
    }

    if (isoNum === '010') {
      continue;
    }

    const geom = f.geometry;
    if (!geom || !geom.coordinates) continue;

    let normalizedPolygons: number[][][][] = [];
    if (geom.type === 'Polygon') {
      normalizedPolygons = [geom.coordinates as number[][][]];
    } else if (geom.type === 'MultiPolygon') {
      normalizedPolygons = geom.coordinates as number[][][][];
    } else {
      continue;
    }

    if (normalizedPolygons.length === 0) continue;

    const englishName = rawName || `Country ${isoNum}`;

    const existing = byIso.get(isoNum);
    if (existing) {
      existing.polygons.push(...normalizedPolygons);
    } else {
      byIso.set(isoNum, { englishName, polygons: [...normalizedPolygons] });
    }
  }

  const results: GeoCountryFeature[] = [];
  for (const [isoNum, data] of byIso.entries()) {
    const info = computeLargestRingInfo(data.polygons);
    results.push({
      isoNum,
      englishName: data.englishName,
      polygons: data.polygons,
      centroid: info.centroid,
      areaWeight: info.areaWeight,
    });
  }

  results.sort((a, b) => a.isoNum.localeCompare(b.isoNum));
  return results;
}

/**
 * Standard 110m geography used by simulation initialization (173 sovereign states, save-compatible).
 */
export function loadWorldGeography(): GeoCountryFeature[] {
  if (cachedFeatures) {
    return cachedFeatures;
  }
  cachedFeatures = parseAtlas(countriesAtlas, false);
  return cachedFeatures;
}

/**
 * High-resolution 50m geography for the HOI4 strategic map (crisp coastlines, islands & frontiers).
 */
export function loadDetailedMapGeography(): GeoCountryFeature[] {
  if (cachedDetailedFeatures) {
    return cachedDetailedFeatures;
  }
  cachedDetailedFeatures = parseAtlas(countriesAtlas50m, true);
  return cachedDetailedFeatures;
}
