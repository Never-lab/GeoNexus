// Compact Natural Earth 10m admin-1 (public domain) into map rings.
// Usage: node scripts/build-admin1.mjs <ne_10m_admin_1.geojson> src/data/admin1.json

import fs from 'node:fs';

const [, , inputPath, outputPath] = process.argv;
if (!inputPath || !outputPath) {
  console.error('Usage: node scripts/build-admin1.mjs <input.geojson> <output.json>');
  process.exit(1);
}

const TOLERANCE = 0.02;

function roundCoord(value) {
  return Math.round(value * 1000) / 1000;
}

function perpendicularDistance(point, start, end) {
  const dx = end[0] - start[0];
  const dy = end[1] - start[1];
  if (dx === 0 && dy === 0) {
    return Math.hypot(point[0] - start[0], point[1] - start[1]);
  }
  const t = ((point[0] - start[0]) * dx + (point[1] - start[1]) * dy) / (dx * dx + dy * dy);
  const projX = start[0] + t * dx;
  const projY = start[1] + t * dy;
  return Math.hypot(point[0] - projX, point[1] - projY);
}

function simplify(points, tolerance) {
  if (points.length <= 4) return points;
  let maxDist = 0;
  let index = 0;
  const last = points.length - 1;
  for (let i = 1; i < last; i++) {
    const dist = perpendicularDistance(points[i], points[0], points[last]);
    if (dist > maxDist) {
      maxDist = dist;
      index = i;
    }
  }
  if (maxDist <= tolerance) return [points[0], points[last]];
  const left = simplify(points.slice(0, index + 1), tolerance);
  const right = simplify(points.slice(index), tolerance);
  return left.slice(0, -1).concat(right);
}

function cleanRing(ring) {
  const rounded = [];
  for (const point of ring) {
    const next = [roundCoord(point[0]), roundCoord(point[1])];
    const prev = rounded[rounded.length - 1];
    if (!prev || prev[0] !== next[0] || prev[1] !== next[1]) rounded.push(next);
  }
  if (rounded.length < 4) return null;
  const simplified = simplify(rounded, TOLERANCE);
  if (simplified.length < 4) return null;
  return simplified;
}

function polygonsOf(geometry) {
  if (!geometry) return [];
  if (geometry.type === 'Polygon') return [geometry.coordinates];
  if (geometry.type === 'MultiPolygon') return geometry.coordinates;
  return [];
}

const geo = JSON.parse(fs.readFileSync(inputPath, 'utf8'));
const provinces = [];

for (const feature of geo.features) {
  const props = feature.properties ?? {};
  const iso2 = typeof props.iso_a2 === 'string' && props.iso_a2.length === 2 ? props.iso_a2 : '';
  const name = props.name_it || props.name || props.name_en || 'Provincia';
  const rings = [];
  for (const polygon of polygonsOf(feature.geometry)) {
    const outer = polygon?.[0];
    if (!outer) continue;
    const cleaned = cleanRing(outer);
    if (cleaned) rings.push(cleaned);
  }
  if (rings.length === 0) continue;
  provinces.push({
    id: props.iso_3166_2 || props.adm1_code || `${iso2}-${provinces.length}`,
    name,
    iso2,
    rings,
  });
}

fs.writeFileSync(
  outputPath,
  JSON.stringify({
    source: 'Natural Earth 10m admin-1 states and provinces, public domain',
    provinces,
  })
);

console.log(`wrote ${provinces.length} provinces to ${outputPath}`);
