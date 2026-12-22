import { describe, expect, it } from 'vitest';
import {
  findProvinceAt,
  getCountryProvinceBBoxes,
  getProvincesByCountry,
  loadMapProvinces,
} from './provinceLoader';

const EXPECTED_ITALY_REGIONS = [
  'Piemonte',
  "Valle d'Aosta",
  'Lombardia',
  'Trentino-Alto Adige',
  'Veneto',
  'Friuli-Venezia Giulia',
  'Liguria',
  'Emilia-Romagna',
  'Toscana',
  'Umbria',
  'Marche',
  'Lazio',
  'Abruzzo',
  'Molise',
  'Campania',
  'Puglia',
  'Basilicata',
  'Calabria',
  'Sicilia',
  'Sardegna',
] as const;

const EXPECTED_FRENCH_METRO_REGIONS = [
  'Île-de-France',
  'Auvergne-Rhône-Alpes',
  'Nouvelle-Aquitaine',
  'Occitania',
  'Alta Francia',
  'Grand Est',
  'Provenza-Alpi-Costa Azzurra',
  'Paesi della Loira',
  'Bretagna',
  'Normandia',
  'Borgogna-Franca Contea',
  'Centro-Valle della Loira',
  'Corsica',
] as const;

const EXPECTED_SPANISH_COMMUNITIES = [
  'Andalusia',
  'Catalogna',
  'Comunità di Madrid',
  'Comunità Valenciana',
  'Galizia',
  'Castiglia e León',
  'Paesi Baschi',
  'Castiglia-La Mancia',
  'Isole Canarie',
  'Regione di Murcia',
  'Aragona',
  'Estremadura',
  'Isole Baleari',
  'Asturie',
  'Navarra',
  'Cantabria',
  'La Rioja',
] as const;

describe('Real-world map regions (admin1)', () => {
  it('contains Italy dissolved into its exact 20 authentic Italian Regions', () => {
    const byCountry = getProvincesByCountry();
    const italy = byCountry.get('IT') ?? [];

    expect(italy.length).toBe(20);
    const names = italy.map((r) => r.name);
    expect(new Set(names)).toEqual(new Set(EXPECTED_ITALY_REGIONS));

    // Every Italian region must stay inside Italy's geographic bounding box
    for (const region of italy) {
      expect(region.rings.length).toBeGreaterThan(0);
      expect(region.bbox).toBeDefined();
      const [minLon, minLat, maxLon, maxLat] = region.bbox!;
      expect(minLon).toBeGreaterThanOrEqual(6.4);
      expect(maxLon).toBeLessThanOrEqual(18.8);
      expect(minLat).toBeGreaterThanOrEqual(35.3);
      expect(maxLat).toBeLessThanOrEqual(47.2);
    }
  });

  it('merges France, Spain, and United Kingdom into authentic real-world regions', () => {
    const byCountry = getProvincesByCountry();

    const france = byCountry.get('FR') ?? [];
    expect(france.length).toBeGreaterThanOrEqual(13);
    expect(france.length).toBeLessThanOrEqual(20);
    const frNames = new Set(france.map((r) => r.name));
    for (const metro of EXPECTED_FRENCH_METRO_REGIONS) {
      expect(frNames.has(metro)).toBe(true);
    }

    const spain = byCountry.get('ES') ?? [];
    expect(spain.length).toBeGreaterThanOrEqual(17);
    expect(spain.length).toBeLessThanOrEqual(20);
    const esNames = new Set(spain.map((r) => r.name));
    for (const comm of EXPECTED_SPANISH_COMMUNITIES) {
      expect(esNames.has(comm)).toBe(true);
    }

    const uk = byCountry.get('GB') ?? [];
    expect(uk.length).toBeGreaterThanOrEqual(4);
    expect(uk.length).toBeLessThanOrEqual(15);
    const ukNames = new Set(uk.map((r) => r.name));
    expect(ukNames.has('Scozia')).toBe(true);
    expect(ukNames.has('Galles')).toBe(true);
    expect(ukNames.has('Irlanda del Nord')).toBe(true);
    expect(ukNames.has('Grande Londra')).toBe(true);

    // Other European cleanups & preserved major federations
    expect((byCountry.get('BE') ?? []).length).toBe(3);
    expect((byCountry.get('IE') ?? []).length).toBe(4);
    expect((byCountry.get('PT') ?? []).length).toBe(7);
    expect((byCountry.get('DE') ?? []).length).toBe(16);
    expect((byCountry.get('US') ?? []).length).toBe(51);
  });

  it('validates closed non-empty rings and lon/lat bounds for every region globally', () => {
    const provinces = loadMapProvinces();
    expect(provinces.length).toBeGreaterThan(2500);
    expect(provinces.length).toBeLessThan(4000);

    let invalidMeta = 0;
    let emptyRings = 0;
    let unclosedRings = 0;
    let invalidCoords = 0;

    for (let pIdx = 0; pIdx < provinces.length; pIdx++) {
      const region = provinces[pIdx];
      if (!region.id || !region.name || !region.bbox || !region.center || region.rings.length === 0) {
        invalidMeta++;
        continue;
      }

      for (let rIdx = 0; rIdx < region.rings.length; rIdx++) {
        const ring = region.rings[rIdx];
        if (ring.length < 4) {
          emptyRings++;
          continue;
        }
        const first = ring[0];
        const last = ring[ring.length - 1];
        if (first[0] !== last[0] || first[1] !== last[1]) {
          unclosedRings++;
        }

        for (let i = 0; i < ring.length; i++) {
          const lon = ring[i][0];
          const lat = ring[i][1];
          if (
            !Number.isFinite(lon) ||
            !Number.isFinite(lat) ||
            lon < -180 ||
            lon > 180 ||
            lat < -90 ||
            lat > 90
          ) {
            invalidCoords++;
          }
        }
      }
    }

    expect(invalidMeta).toBe(0);
    expect(emptyRings).toBe(0);
    expect(unclosedRings).toBe(0);
    expect(invalidCoords).toBe(0);

    const countryBoxes = getCountryProvinceBBoxes();
    expect(countryBoxes.has('IT')).toBe(true);
    expect(countryBoxes.has('FR')).toBe(true);
  });

  it('supports fast spatial hit-testing for iconic European cities and regions', () => {
    expect(findProvinceAt(9.19, 45.46, 'IT')?.name).toBe('Lombardia'); // Milano
    expect(findProvinceAt(12.49, 41.90, 'IT')?.name).toBe('Lazio'); // Roma
    expect(findProvinceAt(11.25, 43.77, 'IT')?.name).toBe('Toscana'); // Firenze
    expect(findProvinceAt(12.33, 45.44, 'IT')?.name).toBe('Veneto'); // Venezia
    expect(findProvinceAt(13.77, 45.65, 'IT')?.name).toBe('Friuli-Venezia Giulia'); // Trieste
    expect(findProvinceAt(13.36, 38.12, 'IT')?.name).toBe('Sicilia'); // Palermo
    expect(findProvinceAt(9.12, 39.22, 'IT')?.name).toBe('Sardegna'); // Cagliari
    expect(findProvinceAt(8.93, 44.41, 'IT')?.name).toBe('Liguria'); // Genova
    expect(findProvinceAt(2.35, 48.86, 'FR')?.name).toBe('Île-de-France'); // Parigi
    expect(findProvinceAt(2.17, 41.39, 'ES')?.name).toBe('Catalogna'); // Barcellona
    expect(findProvinceAt(-0.12, 51.51, 'GB')?.name).toBe('Grande Londra'); // Londra
    expect(findProvinceAt(-3.19, 55.95, 'GB')?.name).toBe('Scozia'); // Edimburgo
  });
});
