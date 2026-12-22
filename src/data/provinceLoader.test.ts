import { describe, expect, it } from 'vitest';
import { loadMapProvinces } from './provinceLoader';

describe('Map provinces', () => {
  it('loads Natural Earth admin-1 rings, including Italian provinces', () => {
    const provinces = loadMapProvinces();
    const italy = provinces.filter((province) => province.iso2 === 'IT');
    expect(provinces.length).toBeGreaterThan(4000);
    expect(italy.length).toBe(110);
    expect(italy.some((province) => province.name === 'Milano')).toBe(true);
    expect(italy.find((province) => province.name === 'Milano')?.rings[0].length).toBeGreaterThan(8);
  });
});
