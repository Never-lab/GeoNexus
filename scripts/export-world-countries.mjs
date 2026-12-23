import { writeFileSync, mkdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { feature } from 'topojson-client';
import atlas from 'world-atlas/countries-110m.json' with { type: 'json' };

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const outDir = join(root, 'native', 'assets');
const outFile = join(outDir, 'world_countries.geojson');

const collection = feature(atlas, atlas.objects.countries);
mkdirSync(outDir, { recursive: true });
writeFileSync(outFile, JSON.stringify(collection));
console.log(`Wrote ${collection.features.length} features to ${outFile}`);
