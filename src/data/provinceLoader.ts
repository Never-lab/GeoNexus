import admin1 from './admin1.json';

export interface MapProvince {
  id: string;
  name: string;
  iso2: string;
  rings: number[][][];
}

interface Admin1File {
  source: string;
  provinces: MapProvince[];
}

let cached: MapProvince[] | null = null;

/** Natural Earth 10m admin-1 rings, compacted for the strategic map. */
export function loadMapProvinces(): MapProvince[] {
  if (cached) return cached;
  cached = (admin1 as Admin1File).provinces;
  return cached;
}
