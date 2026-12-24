import { writeFileSync, mkdirSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { feature } from 'topojson-client';
import atlas from 'world-atlas/countries-50m.json' with { type: 'json' };

// 50m features without ISO numeric ids (same table as src/data/geoLoader.ts):
// numeric fallbacks merge into an existing country in the Rust loader.
const NO_ID_FALLBACK = {
  Somaliland: '706',
  'N. Cyprus': '196',
  'Siachen Glacier': '356',
  Kosovo: 'XKX',
  'Indian Ocean Ter.': 'IOT',
};

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const outDir = join(root, 'native', 'assets');
const outFile = join(outDir, 'world_countries.geojson');

const collection = feature(atlas, atlas.objects.countries);
for (const feature of collection.features) {
  const name = feature.properties?.name;
  if (feature.id == null && name && NO_ID_FALLBACK[name]) {
    feature.id = NO_ID_FALLBACK[name];
  }
}
// Keep only the sovereign ISO set already in the shipped asset (economy seeds
// key on it); 50m also carries small territories the game does not model.
const keepIds = new Set(
  JSON.parse(readFileSync(outFile, 'utf8')).features.map((f) =>
    String(f.id).padStart(3, '0'),
  ),
);
collection.features = collection.features.filter((f) => {
  if (f.id == null) return false;
  return keepIds.has(String(f.id).padStart(3, '0'));
});
mkdirSync(outDir, { recursive: true });
writeFileSync(outFile, JSON.stringify(collection));
console.log(`Wrote ${collection.features.length} features to ${outFile}`);
