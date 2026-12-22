// Build and optimize real-world regional polygons for GeoNexus 2026 from Natural Earth 10m admin-1.
// Supports either a raw Natural Earth GeoJSON FeatureCollection OR an existing admin1.json file.
// Usage: node scripts/build-admin1.mjs <input.geojson|admin1.json> <output.json>

import fs from 'node:fs';

const [, , inputPath, outputPath] = process.argv;
if (!inputPath || !outputPath) {
  console.error('Usage: node scripts/build-admin1.mjs <input.geojson|admin1.json> <output.json>');
  process.exit(1);
}

// ============================================================================
// REAL-WORLD REGIONAL GROUPINGS (ISO-3166-2 -> Authentic Regional Units)
// ============================================================================

const REGION_GROUPS = {
  // Italy: 110 provinces -> EXACTLY 20 real Italian Regions
  IT: [
    { id: 'IT-21', name: 'Piemonte', members: ['IT-TO', 'IT-VC', 'IT-NO', 'IT-CN', 'IT-AT', 'IT-AL', 'IT-BI', 'IT-VB'] },
    { id: 'IT-23', name: "Valle d'Aosta", members: ['IT-AO'] },
    { id: 'IT-25', name: 'Lombardia', members: ['IT-VA', 'IT-CO', 'IT-SO', 'IT-MI', 'IT-BG', 'IT-BS', 'IT-PV', 'IT-CR', 'IT-MN', 'IT-LC', 'IT-LO', 'IT-MB'] },
    { id: 'IT-32', name: 'Trentino-Alto Adige', members: ['IT-BZ', 'IT-TN'] },
    { id: 'IT-34', name: 'Veneto', members: ['IT-VR', 'IT-VI', 'IT-BL', 'IT-TV', 'IT-VE', 'IT-PD', 'IT-RO'] },
    { id: 'IT-36', name: 'Friuli-Venezia Giulia', members: ['IT-UD', 'IT-GO', 'IT-TS', 'IT-PN'] },
    { id: 'IT-42', name: 'Liguria', members: ['IT-IM', 'IT-SV', 'IT-GE', 'IT-SP'] },
    { id: 'IT-45', name: 'Emilia-Romagna', members: ['IT-PC', 'IT-PR', 'IT-RE', 'IT-MO', 'IT-BO', 'IT-FE', 'IT-RA', 'IT-FC', 'IT-RN'] },
    { id: 'IT-52', name: 'Toscana', members: ['IT-MS', 'IT-LU', 'IT-PT', 'IT-FI', 'IT-LI', 'IT-PI', 'IT-AR', 'IT-SI', 'IT-GR', 'IT-PO'] },
    { id: 'IT-55', name: 'Umbria', members: ['IT-PG', 'IT-TR'] },
    { id: 'IT-57', name: 'Marche', members: ['IT-PU', 'IT-AN', 'IT-MC', 'IT-AP', 'IT-FM'] },
    { id: 'IT-62', name: 'Lazio', members: ['IT-VT', 'IT-RI', 'IT-RM', 'IT-LT', 'IT-FR'] },
    { id: 'IT-65', name: 'Abruzzo', members: ['IT-AQ', 'IT-TE', 'IT-PE', 'IT-CH'] },
    { id: 'IT-67', name: 'Molise', members: ['IT-CB', 'IT-IS'] },
    { id: 'IT-72', name: 'Campania', members: ['IT-CE', 'IT-BN', 'IT-NA', 'IT-AV', 'IT-SA'] },
    { id: 'IT-75', name: 'Puglia', members: ['IT-FG', 'IT-BA', 'IT-TA', 'IT-BR', 'IT-LE', 'IT-BT'] },
    { id: 'IT-77', name: 'Basilicata', members: ['IT-PZ', 'IT-MT'] },
    { id: 'IT-78', name: 'Calabria', members: ['IT-CS', 'IT-CZ', 'IT-RC', 'IT-KR', 'IT-VV'] },
    { id: 'IT-82', name: 'Sicilia', members: ['IT-TP', 'IT-PA', 'IT-ME', 'IT-AG', 'IT-CL', 'IT-EN', 'IT-CT', 'IT-RG', 'IT-SR'] },
    { id: 'IT-88', name: 'Sardegna', members: ['IT-SS', 'IT-NU', 'IT-CA', 'IT-OR', 'IT-OT', 'IT-OG', 'IT-VS', 'IT-CI'] },
  ],

  // France: 101 départements -> 13 metropolitan Regions + 5 overseas regions (18 total)
  FR: [
    { id: 'FR-IDF', name: 'Île-de-France', members: ['FR-75', 'FR-77', 'FR-78', 'FR-91', 'FR-92', 'FR-93', 'FR-94', 'FR-95'] },
    { id: 'FR-ARA', name: 'Auvergne-Rhône-Alpes', members: ['FR-01', 'FR-03', 'FR-07', 'FR-15', 'FR-26', 'FR-38', 'FR-42', 'FR-43', 'FR-63', 'FR-69', 'FR-73', 'FR-74'] },
    { id: 'FR-NAQ', name: 'Nouvelle-Aquitaine', members: ['FR-16', 'FR-17', 'FR-19', 'FR-23', 'FR-24', 'FR-33', 'FR-40', 'FR-47', 'FR-64', 'FR-79', 'FR-86', 'FR-87'] },
    { id: 'FR-OCC', name: 'Occitania', members: ['FR-09', 'FR-11', 'FR-12', 'FR-30', 'FR-31', 'FR-32', 'FR-34', 'FR-46', 'FR-48', 'FR-65', 'FR-66', 'FR-81', 'FR-82'] },
    { id: 'FR-HDF', name: 'Alta Francia', members: ['FR-02', 'FR-59', 'FR-60', 'FR-62', 'FR-80'] },
    { id: 'FR-GES', name: 'Grand Est', members: ['FR-08', 'FR-10', 'FR-51', 'FR-52', 'FR-54', 'FR-55', 'FR-57', 'FR-67', 'FR-68', 'FR-88'] },
    { id: 'FR-PAC', name: 'Provenza-Alpi-Costa Azzurra', members: ['FR-04', 'FR-05', 'FR-06', 'FR-13', 'FR-83', 'FR-84'] },
    { id: 'FR-PDL', name: 'Paesi della Loira', members: ['FR-44', 'FR-49', 'FR-53', 'FR-72', 'FR-85'] },
    { id: 'FR-BRE', name: 'Bretagna', members: ['FR-22', 'FR-29', 'FR-35', 'FR-56'] },
    { id: 'FR-NOR', name: 'Normandia', members: ['FR-14', 'FR-27', 'FR-50', 'FR-61', 'FR-76'] },
    { id: 'FR-BFC', name: 'Borgogna-Franca Contea', members: ['FR-21', 'FR-25', 'FR-39', 'FR-58', 'FR-70', 'FR-71', 'FR-89', 'FR-90'] },
    { id: 'FR-CVL', name: 'Centro-Valle della Loira', members: ['FR-18', 'FR-28', 'FR-36', 'FR-37', 'FR-41', 'FR-45'] },
    { id: 'FR-COR', name: 'Corsica', members: ['FR-2A', 'FR-2B'] },
    { id: 'FR-973', name: 'Guyana francese', members: ['FR-GF'] },
    { id: 'FR-971', name: 'Guadalupa', members: ['FR-GP'] },
    { id: 'FR-972', name: 'Martinica', members: ['FR-MQ'] },
    { id: 'FR-974', name: 'Riunione', members: ['FR-RE'] },
    { id: 'FR-976', name: 'Mayotte', members: ['FR-YT'] },
  ],

  // Spain: 52 provinces -> 17 Autonomous Communities + Ceuta + Melilla (19 total)
  ES: [
    { id: 'ES-AN', name: 'Andalusia', members: ['ES-AL', 'ES-CA', 'ES-CO', 'ES-GR', 'ES-H', 'ES-J', 'ES-MA', 'ES-SE'] },
    { id: 'ES-AR', name: 'Aragona', members: ['ES-HU', 'ES-TE', 'ES-Z'] },
    { id: 'ES-AS', name: 'Asturie', members: ['ES-O'] },
    { id: 'ES-IB', name: 'Isole Baleari', members: ['ES-PM'] },
    { id: 'ES-CN', name: 'Isole Canarie', members: ['ES-GC', 'ES-TF'] },
    { id: 'ES-CB', name: 'Cantabria', members: ['ES-S'] },
    { id: 'ES-CL', name: 'Castiglia e León', members: ['ES-AV', 'ES-BU', 'ES-LE', 'ES-P', 'ES-SA', 'ES-SG', 'ES-SO', 'ES-VA', 'ES-ZA'] },
    { id: 'ES-CM', name: 'Castiglia-La Mancia', members: ['ES-AB', 'ES-CR', 'ES-CU', 'ES-GU', 'ES-TO'] },
    { id: 'ES-CT', name: 'Catalogna', members: ['ES-B', 'ES-GI', 'ES-L', 'ES-T'] },
    { id: 'ES-VC', name: 'Comunità Valenciana', members: ['ES-A', 'ES-CS', 'ES-V'] },
    { id: 'ES-EX', name: 'Estremadura', members: ['ES-BA', 'ES-CC'] },
    { id: 'ES-GA', name: 'Galizia', members: ['ES-C', 'ES-LU', 'ES-OR', 'ES-PO'] },
    { id: 'ES-MD', name: 'Comunità di Madrid', members: ['ES-M'] },
    { id: 'ES-MC', name: 'Regione di Murcia', members: ['ES-MU'] },
    { id: 'ES-NC', name: 'Navarra', members: ['ES-NA'] },
    { id: 'ES-PV', name: 'Paesi Baschi', members: ['ES-BI', 'ES-SS', 'ES-VI'] },
    { id: 'ES-RI', name: 'La Rioja', members: ['ES-LO'] },
    { id: 'ES-CE', name: 'Ceuta', members: ['ES-CE'] },
    { id: 'ES-ML', name: 'Melilla', members: ['ES-ML'] },
  ],

  // United Kingdom: 230 council districts -> 12 official UK ITL-1 Regions & Nations
  // (9 Regions of England + Scozia + Galles + Irlanda del Nord)
  GB: [
    {
      id: 'GB-SCT',
      name: 'Scozia',
      members: [
        'GB-SCB', 'GB-DGY', 'GB-CLK', 'GB-STG', 'GB-FAL', 'GB-WLN', 'GB-EDH', 'GB-MLN',
        'GB-ELN', 'GB-SAY', 'GB-NAY', 'GB-IVC', 'GB-RFW', 'GB-WDU', 'GB-AGB', 'GB-HLD',
        'GB-MRY', 'GB-ABD', 'GB-ABE', 'GB-ANS', 'GB-DND', 'GB-PKN', 'GB-FIF', 'GB-ELS',
        'GB-ORK', 'GB-ZET', 'GB-NLK', 'GB-EDU', 'GB-GLG', 'GB-ERW', 'GB-EAY', 'GB-SLK',
      ],
    },
    {
      id: 'GB-WLS',
      name: 'Galles',
      members: [
        'GB-FLN', 'GB-WRX', 'GB-POW', 'GB-MON', 'GB-NWP', 'GB-CRF', 'GB-VGL', 'GB-BGE',
        'GB-NTL', 'GB-SWA', 'GB-CMN', 'GB-PEM', 'GB-CGN', 'GB-GWN', 'GB-CWY', 'GB-DEN',
        'GB-AGY', 'GB-CAY', 'GB-RCT', 'GB-BGW', 'GB-TOF', 'GB-MTY',
      ],
    },
    {
      id: 'GB-NIR',
      name: 'Irlanda del Nord',
      members: [
        'GB-DRY', 'GB-STB', 'GB-FER', 'GB-DGN', 'GB-ARM', 'GB-NYM', 'GB-LMV', 'GB-CLR',
        'GB-MYL', 'GB-LRN', 'GB-CKF', 'GB-NTA', 'GB-BFS', 'GB-NDN', 'GB-ARD', 'GB-DOW',
        'GB-MFT', 'GB-OMH', 'GB-CKT', 'GB-CGV', 'GB-BNB', 'GB-ANT', 'GB-LSB', 'GB-BLY',
        'GB-BLA', 'GB-CSR',
      ],
    },
    {
      id: 'GB-UKC',
      name: 'Nord Est',
      members: [
        'GB-NBL', 'GB-NTY', 'GB-STY', 'GB-SND', 'GB-DUR', 'GB-HPL',
        'GB-RCC', 'GB-STT', 'GB-DAL', 'GB-MDB', 'GB-GAT', 'GB-NET',
      ],
    },
    {
      id: 'GB-UKD',
      name: 'Nord Ovest',
      members: [
        'GB-CHW', 'GB-CMA', 'GB-WRL', 'GB-HAL', 'GB-KWL', 'GB-LIV', 'GB-SFT', 'GB-LAN',
        'GB-BPL', 'GB-SHN', 'GB-CHE', 'GB-WGN', 'GB-SKP', 'GB-WRT', 'GB-BBD', 'GB-SLF',
        'GB-BOL', 'GB-TRF', 'GB-MAN', 'GB-OLD', 'GB-RCH', 'GB-TAM', 'GB-BUR',
      ],
    },
    {
      id: 'GB-UKE',
      name: 'Yorkshire e Humber',
      members: [
        'GB-NYK', 'GB-ERY', 'GB-KHL', 'GB-NLN', 'GB-NEL', 'GB-YOR', 'GB-DNC', 'GB-ROT',
        'GB-SHF', 'GB-CLD', 'GB-KIR', 'GB-LDS', 'GB-BRD', 'GB-WKF', 'GB-BNS',
      ],
    },
    {
      id: 'GB-UKF',
      name: 'Midlands Orientali',
      members: ['GB-LIN', 'GB-RUT', 'GB-NTT', 'GB-NTH', 'GB-LEC', 'GB-DBY', 'GB-NGM', 'GB-LCE', 'GB-DER'],
    },
    {
      id: 'GB-UKG',
      name: 'Midlands Occidentali',
      members: [
        'GB-SHR', 'GB-HEF', 'GB-STE', 'GB-TFW', 'GB-STS', 'GB-WOR', 'GB-WAR',
        'GB-SOL', 'GB-COV', 'GB-BIR', 'GB-SAW', 'GB-DUD', 'GB-WLL', 'GB-WLV',
      ],
    },
    {
      id: 'GB-UKH',
      name: "Est dell'Inghilterra",
      members: [
        'GB-NFK', 'GB-SFK', 'GB-ESS', 'GB-SOS', 'GB-THR', 'GB-HRT',
        'GB-CAM', 'GB-LUT', 'GB-CBF', 'GB-BDF', 'GB-PTE',
      ],
    },
    {
      id: 'GB-UKI',
      name: 'Grande Londra',
      members: [
        'GB-WND', 'GB-MRT', 'GB-WSM', 'GB-KEC', 'GB-HNS', 'GB-EAL', 'GB-HMF', 'GB-RIC',
        'GB-TWH', 'GB-ENF', 'GB-BNE', 'GB-WFT', 'GB-RDB', 'GB-HAV', 'GB-BEX', 'GB-STN',
        'GB-HIL', 'GB-BEN', 'GB-HRW', 'GB-CMD', 'GB-ISL', 'GB-LBH', 'GB-SWK', 'GB-CRY',
        'GB-LEW', 'GB-HRY', 'GB-KTT', 'GB-NWM', 'GB-GRE', 'GB-HCK', 'GB-BDG', 'GB-BRY',
      ],
    },
    {
      id: 'GB-UKJ',
      name: 'Sud Est',
      members: [
        'GB-KEN', 'GB-MDW', 'GB-ESX', 'GB-BNH', 'GB-WSX', 'GB-HAM', 'GB-POR', 'GB-STH',
        'GB-IOW', 'GB-MIK', 'GB-BKM', 'GB-OXF', 'GB-WBK', 'GB-WOK', 'GB-BRC', 'GB-WNM',
        'GB-SLG', 'GB-RDG', 'GB-SRY',
      ],
    },
    {
      id: 'GB-UKK',
      name: 'Sud Ovest',
      members: [
        'GB-GLS', 'GB-DOR', 'GB-POL', 'GB-DEV', 'GB-TOB', 'GB-PLY', 'GB-CON', 'GB-SOM',
        'GB-NSM', 'GB-BST', 'GB-SGC', 'GB-IOS', 'GB-SWD', 'GB-BAS', 'GB-WIL',
      ],
    },
  ],

  // Belgium: 11 provinces -> 3 official Regions
  BE: [
    { id: 'BE-VLG', name: 'Fiandre', members: ['BE-VWV', 'BE-VOV', 'BE-VAN', 'BE-VLI', 'BE-VBR'] },
    { id: 'BE-WAL', name: 'Vallonia', members: ['BE-WHT', 'BE-WNA', 'BE-WLX', 'BE-WLG', 'BE-WBR'] },
    { id: 'BE-BRU', name: 'Bruxelles-Capitale', members: ['BE-BRU'] },
  ],

  // Ireland: 34 councils -> 4 authentic Irish Provinces
  IE: [
    { id: 'IE-L', name: 'Leinster', members: ['IE-LH', 'IE-D', 'IE-WW', 'IE-WX', 'IE-KK', 'IE-MH', 'IE-KE', 'IE-CW', 'IE-LS', 'IE-OY', 'IE-WH', 'IE-LD'] },
    { id: 'IE-M', name: 'Munster', members: ['IE-WD', 'IE-CO', 'IE-KY', 'IE-LK', 'IE-CE', 'IE-TA'] },
    { id: 'IE-C', name: 'Connacht', members: ['IE-LM', 'IE-G', 'IE-MO', 'IE-SO', 'IE-RN'] },
    { id: 'IE-U', name: 'Ulster', members: ['IE-DL', 'IE-CN', 'IE-MN'] },
  ],

  // Portugal: 20 districts -> 7 authentic Portuguese Regions
  PT: [
    { id: 'PT-NO', name: 'Norte', members: ['PT-16', 'PT-03', 'PT-13', 'PT-17', 'PT-04'] },
    { id: 'PT-CE', name: 'Centro', members: ['PT-01', 'PT-18', 'PT-09', 'PT-06', 'PT-05', 'PT-10'] },
    { id: 'PT-LI', name: 'Lisbona', members: ['PT-11', 'PT-14', 'PT-15'] },
    { id: 'PT-AL', name: 'Alentejo', members: ['PT-12', 'PT-07', 'PT-02'] },
    { id: 'PT-AG', name: 'Algarve', members: ['PT-08'] },
    { id: 'PT-20', name: 'Azzorre', members: ['PT-20'] },
    { id: 'PT-30', name: 'Madera', members: ['PT-30'] },
  ],

  // Greece: 14 -> 13 official Administrative Regions (merge tiny Mount Athos into Macedonia Centrale)
  GR: [
    { id: 'GR-A', name: 'Macedonia Orientale e Tracia', members: ['GR-A'] },
    { id: 'GR-B', name: 'Macedonia Centrale', members: ['GR-B', 'GR-69'] },
    { id: 'GR-C', name: 'Macedonia Occidentale', members: ['GR-C'] },
    { id: 'GR-D', name: 'Epiro', members: ['GR-D'] },
    { id: 'GR-E', name: 'Tessaglia', members: ['GR-E'] },
    { id: 'GR-F', name: 'Isole Ionie', members: ['GR-F'] },
    { id: 'GR-G', name: 'Grecia Occidentale', members: ['GR-G'] },
    { id: 'GR-H', name: 'Grecia Centrale', members: ['GR-H'] },
    { id: 'GR-I', name: 'Attica', members: ['GR-A1'] },
    { id: 'GR-J', name: 'Peloponneso', members: ['GR-J'] },
    { id: 'GR-K', name: 'Egeo Settentrionale', members: ['GR-K'] },
    { id: 'GR-L', name: 'Egeo Meridionale', members: ['GR-L'] },
    { id: 'GR-M', name: 'Creta', members: ['GR-M'] },
  ],
};

// Hyper-fragmented small countries (hundreds of tiny municipalities) -> dissolve into clean whole-country unit
const DISSOLVE_WHOLE_COUNTRY = {
  SI: { id: 'SI-00', name: 'Slovenia' },
  LV: { id: 'LV-00', name: 'Lettonia' },
  MK: { id: 'MK-00', name: 'Macedonia del Nord' },
};

// ============================================================================
// GEOMETRY UTILITIES & EXACT 2D PLANAR ARRANGEMENT POLYGON UNION (DISSOLVE)
// ============================================================================

const Q_PREC = 1e9;
function snapQ(v) {
  return Math.round(v * Q_PREC) / Q_PREC;
}

function ptKey(x, y) {
  return `${Math.round(x * Q_PREC)},${Math.round(y * Q_PREC)}`;
}

function signedArea(ring) {
  let a = 0;
  const n = ring.length;
  for (let i = 0; i < n; i++) {
    const p = ring[i];
    const q = ring[(i + 1) % n];
    a += p[0] * q[1] - q[0] * p[1];
  }
  return a * 0.5;
}

function ringBBox(ring) {
  let minX = Infinity;
  let minY = Infinity;
  let maxX = -Infinity;
  let maxY = -Infinity;
  for (let i = 0; i < ring.length; i++) {
    const x = ring[i][0];
    const y = ring[i][1];
    if (x < minX) minX = x;
    if (x > maxX) maxX = x;
    if (y < minY) minY = y;
    if (y > maxY) maxY = y;
  }
  return [minX, minY, maxX, maxY];
}

function cleanOpenRing(rawRing) {
  const pts = [];
  for (let i = 0; i < rawRing.length; i++) {
    const x = snapQ(rawRing[i][0]);
    const y = snapQ(rawRing[i][1]);
    const prev = pts[pts.length - 1];
    if (!prev || prev[0] !== x || prev[1] !== y) {
      pts.push([x, y]);
    }
  }
  while (pts.length > 1 && pts[0][0] === pts[pts.length - 1][0] && pts[0][1] === pts[pts.length - 1][1]) {
    pts.pop();
  }
  if (pts.length < 3) return null;
  const area = signedArea(pts);
  if (Math.abs(area) < 1e-10) return null;
  // Normalize to CCW (positive signed area)
  if (area < 0) pts.reverse();
  return pts;
}

function pointInRingStrict(px, py, ring) {
  let inside = false;
  for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
    const xi = ring[i][0];
    const yi = ring[i][1];
    const xj = ring[j][0];
    const yj = ring[j][1];
    if ((yi > py) !== (yj > py)) {
      const xInt = ((xj - xi) * (py - yi)) / (yj - yi) + xi;
      if (px < xInt) inside = !inside;
    }
  }
  return inside;
}

function distPointToSegSq(px, py, ax, ay, bx, by) {
  const dx = bx - ax;
  const dy = by - ay;
  const lenSq = dx * dx + dy * dy;
  if (lenSq === 0) return (px - ax) * (px - ax) + (py - ay) * (py - ay);
  let t = ((px - ax) * dx + (py - ay) * dy) / lenSq;
  if (t < 0) t = 0;
  else if (t > 1) t = 1;
  const cx = ax + t * dx;
  const cy = ay + t * dy;
  return (px - cx) * (px - cx) + (py - cy) * (py - cy);
}

/**
 * Build a tiny clean convex bridge connecting a pair of close points (aPt on ringA, bPt on ringB)
 * by stepping slightly inward into both rings so the planar union merges them solidly with only
 * clean transversal intersections (zero collinear degeneracies).
 */
function buildPointBridge(ringA, aPt, ringB, bPt) {
  function inwardPoint(ring, pt, step) {
    // Find closest edge on ring to pt and step along its inward (LEFT) normal
    let bestD2 = Infinity;
    let bestNx = 0;
    let bestNy = 0;
    const n = ring.length;
    for (let i = 0; i < n; i++) {
      const u = ring[i];
      const v = ring[(i + 1) % n];
      const dx = v[0] - u[0];
      const dy = v[1] - u[1];
      const l2 = dx * dx + dy * dy;
      if (l2 < 1e-12) continue;
      let t = ((pt[0] - u[0]) * dx + (pt[1] - u[1]) * dy) / l2;
      if (t < 0) t = 0;
      else if (t > 1) t = 1;
      const cx = u[0] + t * dx;
      const cy = u[1] + t * dy;
      const d2 = (pt[0] - cx) ** 2 + (pt[1] - cy) ** 2;
      if (d2 < bestD2) {
        bestD2 = d2;
        const len = Math.sqrt(l2);
        // CCW ring -> inward normal is LEFT = (-dy/len, dx/len)
        bestNx = -dy / len;
        bestNy = dx / len;
      }
    }
    const cand = [pt[0] + bestNx * step, pt[1] + bestNy * step];
    if (pointInRingStrict(cand[0], cand[1], ring)) return cand;
    // Fallback: step towards ring centroid if near a sharp acute tip
    let sx = 0, sy = 0;
    for (const p of ring) { sx += p[0]; sy += p[1]; }
    const cx = sx / n, cy = sy / n;
    const dx = cx - pt[0], dy = cy - pt[1];
    const len = Math.hypot(dx, dy) || 1;
    return [pt[0] + (dx / len) * step, pt[1] + (dy / len) * step];
  }

  const inA = inwardPoint(ringA, aPt, 0.004);
  const inB = inwardPoint(ringB, bPt, 0.004);
  const dx = inB[0] - inA[0];
  const dy = inB[1] - inA[1];
  const len = Math.hypot(dx, dy);
  if (len < 1e-6) return null;
  // Slightly wider perpendicular half-width so bridge solidly overlaps both faces
  const halfW = 0.003;
  const px = (-dy / len) * halfW;
  const py = (dx / len) * halfW;
  return cleanOpenRing([
    [snapQ(inA[0] + px), snapQ(inA[1] + py)],
    [snapQ(inA[0] - px), snapQ(inA[1] - py)],
    [snapQ(inB[0] - px), snapQ(inB[1] - py)],
    [snapQ(inB[0] + px), snapQ(inB[1] + py)],
  ]);
}

function closestPointOnRing(pt, ring) {
  let bestD2 = Infinity;
  let bestPt = ring[0];
  const n = ring.length;
  for (let i = 0; i < n; i++) {
    const u = ring[i];
    const v = ring[(i + 1) % n];
    const dx = v[0] - u[0];
    const dy = v[1] - u[1];
    const l2 = dx * dx + dy * dy;
    let t = l2 > 1e-14 ? ((pt[0] - u[0]) * dx + (pt[1] - u[1]) * dy) / l2 : 0;
    if (t < 0) t = 0;
    else if (t > 1) t = 1;
    const cx = u[0] + t * dx;
    const cy = u[1] + t * dy;
    const d2 = (pt[0] - cx) ** 2 + (pt[1] - cy) ** 2;
    if (d2 < bestD2) {
      bestD2 = d2;
      bestPt = [cx, cy];
    }
  }
  return { pt: bestPt, distSq: bestD2 };
}

/**
 * True topological union (boundary dissolve) of a set of 2D polygons.
 * Pass 1 computes the exact planar arrangement union of input rings.
 * Pass 2 (only if >1 disconnected component remains): detects pairs of components coming
 * from DIFFERENT member provinces separated by a tiny Douglas-Peucker gap (<= 0.014 deg),
 * adds 1-2 clean transversal bridges across the seam ends, and re-unions cleanly so
 * internal province seams dissolve 100% without distorting outer borders or real islands.
 */
function dissolveRings(taggedRings, label = '') {
  const memberRingsList = [];
  for (const item of taggedRings) {
    const rawRing = Array.isArray(item) ? item : item.ring;
    const memberIdx = Array.isArray(item) ? -1 : item.memberIdx;
    const cleaned = cleanOpenRing(rawRing);
    if (cleaned) memberRingsList.push({ ring: cleaned, memberIdx, bbox: ringBBox(cleaned) });
  }
  if (memberRingsList.length === 0) return [];
  if (memberRingsList.length === 1) {
    const r = memberRingsList[0].ring;
    return [r.concat([r[0]])];
  }

  let dissolved = dissolveRingsCore(
    memberRingsList.map((m) => m.ring),
    label
  );

  // Check if any separated output components came from DIFFERENT member provinces and lie
  // within a microscopic Douglas-Peucker gap (<= 0.014 deg) of each other
  if (dissolved.length > 1) {
    const GAP_TOL = 0.014;
    const GAP_TOL_SQ = GAP_TOL * GAP_TOL;
    const comps = dissolved.map((closed) => {
      const open = closed.slice(0, -1);
      const bbox = ringBBox(open);
      const area = Math.abs(signedArea(open));
      // Determine which member provinces lie strictly inside this component
      const members = new Set();
      for (const m of memberRingsList) {
        if (m.memberIdx < 0) continue;
        if (m.bbox[2] < bbox[0] || m.bbox[0] > bbox[2] || m.bbox[3] < bbox[1] || m.bbox[1] > bbox[3]) continue;
        // Find a point strictly inside m.ring (centroid or inset midpoint of longest edge)
        let sx = 0, sy = 0;
        for (const p of m.ring) { sx += p[0]; sy += p[1]; }
        let testX = sx / m.ring.length;
        let testY = sy / m.ring.length;
        if (!pointInRingStrict(testX, testY, m.ring)) {
          const p0 = m.ring[0], p1 = m.ring[1];
          const dx = p1[0] - p0[0], dy = p1[1] - p0[1];
          const len = Math.hypot(dx, dy) || 1;
          testX = (p0[0] + p1[0]) * 0.5 + (-dy / len) * 0.001;
          testY = (p0[1] + p1[1]) * 0.5 + (dx / len) * 0.001;
        }
        if (pointInRingStrict(testX, testY, open)) {
          members.add(m.memberIdx);
        }
      }
      return { open, bbox, area, members };
    });

    const bridges = [];
    for (let i = 0; i < comps.length; i++) {
      const A = comps[i];
      if (A.area < 0.005) continue;
      for (let j = i + 1; j < comps.length; j++) {
        const B = comps[j];
        if (B.area < 0.005) continue;
        // Never bridge two rings belonging to the same member province (e.g. an island of the same county)
        let sharedMember = false;
        for (const m of A.members) {
          if (B.members.has(m)) {
            sharedMember = true;
            break;
          }
        }
        if (sharedMember) continue;
        if (
          A.bbox[2] + GAP_TOL < B.bbox[0] ||
          B.bbox[2] + GAP_TOL < A.bbox[0] ||
          A.bbox[3] + GAP_TOL < B.bbox[1] ||
          B.bbox[3] + GAP_TOL < A.bbox[1]
        ) {
          continue;
        }

        // Collect all close contact pairs between A and B within GAP_TOL
        const contacts = [];
        for (const p of A.open) {
          const hit = closestPointOnRing(p, B.open);
          if (hit.distSq <= GAP_TOL_SQ) contacts.push({ aPt: p, bPt: hit.pt, distSq: hit.distSq });
        }
        for (const q of B.open) {
          const hit = closestPointOnRing(q, A.open);
          if (hit.distSq <= GAP_TOL_SQ) contacts.push({ aPt: hit.pt, bPt: q, distSq: hit.distSq });
        }
        if (contacts.length === 0) continue;

        // Pick the two most widely separated contacts along the seam (sealing both ends turns
        // any gap in between into a closed CW hole that dissolveRingsCore automatically drops!)
        let best1 = contacts[0];
        for (const c of contacts) if (c.distSq < best1.distSq) best1 = c;
        let far1 = best1;
        let far2 = best1;
        let maxSpanSq = 0;
        for (let u = 0; u < contacts.length; u++) {
          for (let v = u + 1; v < contacts.length; v++) {
            const dx = contacts[u].aPt[0] - contacts[v].aPt[0];
            const dy = contacts[u].aPt[1] - contacts[v].aPt[1];
            const d2 = dx * dx + dy * dy;
            if (d2 > maxSpanSq) {
              maxSpanSq = d2;
              far1 = contacts[u];
              far2 = contacts[v];
            }
          }
        }

        const b1 = buildPointBridge(A.open, far1.aPt, B.open, far1.bPt);
        if (b1) bridges.push(b1);
        if (maxSpanSq > 0.0004) {
          const b2 = buildPointBridge(A.open, far2.aPt, B.open, far2.bPt);
          if (b2) bridges.push(b2);
        }
      }
    }

    if (bridges.length > 0) {
      dissolved = dissolveRingsCore(
        comps.map((c) => c.open).concat(bridges),
        `${label} (bridged)`
      );
    }
  }

  return dissolved;
}

function dissolveRingsCore(inputRings, label = '') {
  if (inputRings.length === 0) return [];
  if (inputRings.length === 1) {
    const r = inputRings[0];
    return [r.concat([r[0]])];
  }

  // Build flat segment list belonging to each input ring
  const segs = [];
  const ringSegRanges = [];
  for (let rIdx = 0; rIdx < inputRings.length; rIdx++) {
    const ring = inputRings[rIdx];
    const startSeg = segs.length;
    const n = ring.length;
    for (let i = 0; i < n; i++) {
      const a = ring[i];
      const b = ring[(i + 1) % n];
      if (a[0] === b[0] && a[1] === b[1]) continue;
      segs.push({
        ax: a[0],
        ay: a[1],
        bx: b[0],
        by: b[1],
        minX: a[0] < b[0] ? a[0] : b[0],
        maxX: a[0] > b[0] ? a[0] : b[0],
        minY: a[1] < b[1] ? a[1] : b[1],
        maxY: a[1] > b[1] ? a[1] : b[1],
        splits: [
          { t: 0, x: a[0], y: a[1] },
          { t: 1, x: b[0], y: b[1] },
        ],
      });
    }
    ringSegRanges.push([startSeg, segs.length]);
  }

  const SEG_EPS = 1e-7;
  const T_EPS = 1e-9;

  // Pairwise segment intersection & T-junction / collinear overlap splitting
  for (let i = 0; i < segs.length; i++) {
    const s1 = segs[i];
    const d1x = s1.bx - s1.ax;
    const d1y = s1.by - s1.ay;
    const len1Sq = d1x * d1x + d1y * d1y;
    if (len1Sq === 0) continue;

    for (let j = i + 1; j < segs.length; j++) {
      const s2 = segs[j];
      if (
        s1.maxX + SEG_EPS < s2.minX ||
        s2.maxX + SEG_EPS < s1.minX ||
        s1.maxY + SEG_EPS < s2.minY ||
        s2.maxY + SEG_EPS < s1.minY
      ) {
        continue;
      }

      const d2x = s2.bx - s2.ax;
      const d2y = s2.by - s2.ay;
      const len2Sq = d2x * d2x + d2y * d2y;
      if (len2Sq === 0) continue;

      const cross = d1x * d2y - d1y * d2x;
      const rx = s2.ax - s1.ax;
      const ry = s2.ay - s1.ay;

      if (Math.abs(cross) > 1e-13 * Math.sqrt(len1Sq * len2Sq)) {
        const t = (rx * d2y - ry * d2x) / cross;
        const u = (rx * d1y - ry * d1x) / cross;
        if (t >= -T_EPS && t <= 1 + T_EPS && u >= -T_EPS && u <= 1 + T_EPS) {
          const tc = Math.max(0, Math.min(1, t));
          const uc = Math.max(0, Math.min(1, u));
          let px;
          let py;
          if (tc <= T_EPS) {
            px = s1.ax;
            py = s1.ay;
          } else if (tc >= 1 - T_EPS) {
            px = s1.bx;
            py = s1.by;
          } else if (uc <= T_EPS) {
            px = s2.ax;
            py = s2.ay;
          } else if (uc >= 1 - T_EPS) {
            px = s2.bx;
            py = s2.by;
          } else {
            px = snapQ(s1.ax + tc * d1x);
            py = snapQ(s1.ay + tc * d1y);
          }
          if (tc > T_EPS && tc < 1 - T_EPS) s1.splits.push({ t: tc, x: px, y: py });
          if (uc > T_EPS && uc < 1 - T_EPS) s2.splits.push({ t: uc, x: px, y: py });
        }
      } else {
        // Collinear / parallel overlap check
        const perpDistSq = (rx * d1y - ry * d1x) ** 2 / len1Sq;
        if (perpDistSq <= SEG_EPS * SEG_EPS) {
          const t2a = ((s2.ax - s1.ax) * d1x + (s2.ay - s1.ay) * d1y) / len1Sq;
          const t2b = ((s2.bx - s1.ax) * d1x + (s2.by - s1.ay) * d1y) / len1Sq;
          if (t2a > T_EPS && t2a < 1 - T_EPS) s1.splits.push({ t: t2a, x: s2.ax, y: s2.ay });
          if (t2b > T_EPS && t2b < 1 - T_EPS) s1.splits.push({ t: t2b, x: s2.bx, y: s2.by });

          const u1a = ((s1.ax - s2.ax) * d2x + (s1.ay - s2.ay) * d2y) / len2Sq;
          const u1b = ((s1.bx - s2.ax) * d2x + (s1.by - s2.ay) * d2y) / len2Sq;
          if (u1a > T_EPS && u1a < 1 - T_EPS) s2.splits.push({ t: u1a, x: s1.ax, y: s1.ay });
          if (u1b > T_EPS && u1b < 1 - T_EPS) s2.splits.push({ t: u1b, x: s1.bx, y: s1.by });
        }
      }
    }
  }

  // Rebuild split input rings (so point-in-polygon tests use bit-identical split edges)
  // and collect unique undirected elementary segments
  const splitPolys = [];
  const elemMap = new Map();

  for (let rIdx = 0; rIdx < ringSegRanges.length; rIdx++) {
    const [startSeg, endSeg] = ringSegRanges[rIdx];
    const polyPts = [];
    for (let sIdx = startSeg; sIdx < endSeg; sIdx++) {
      const s = segs[sIdx];
      s.splits.sort((a, b) => a.t - b.t);
      const uniquePts = [];
      for (let k = 0; k < s.splits.length; k++) {
        const sp = s.splits[k];
        const prev = uniquePts[uniquePts.length - 1];
        if (!prev || prev[0] !== sp.x || prev[1] !== sp.y) {
          uniquePts.push([sp.x, sp.y]);
        }
      }
      for (let k = 0; k < uniquePts.length - 1; k++) {
        const u = uniquePts[k];
        const v = uniquePts[k + 1];
        const ku = ptKey(u[0], u[1]);
        const kv = ptKey(v[0], v[1]);
        if (ku === kv) continue;

        const prevPoly = polyPts[polyPts.length - 1];
        if (!prevPoly || prevPoly[0] !== u[0] || prevPoly[1] !== u[1]) {
          polyPts.push(u);
        }

        const undirKey = ku < kv ? `${ku}|${kv}` : `${kv}|${ku}`;
        if (!elemMap.has(undirKey)) {
          elemMap.set(undirKey, {
            ux: u[0],
            uy: u[1],
            vx: v[0],
            vy: v[1],
            ku,
            kv,
            minX: u[0] < v[0] ? u[0] : v[0],
            maxX: u[0] > v[0] ? u[0] : v[0],
            minY: u[1] < v[1] ? u[1] : v[1],
            maxY: u[1] > v[1] ? u[1] : v[1],
          });
        }
      }
    }
    if (polyPts.length >= 3) {
      const bbox = ringBBox(polyPts);
      splitPolys.push({ pts: polyPts, minX: bbox[0], minY: bbox[1], maxX: bbox[2], maxY: bbox[3] });
    }
  }

  const elems = Array.from(elemMap.values());

  function isInUnion(px, py) {
    for (let i = 0; i < splitPolys.length; i++) {
      const p = splitPolys[i];
      if (px < p.minX || px > p.maxX || py < p.minY || py > p.maxY) continue;
      if (pointInRingStrict(px, py, p.pts)) return true;
    }
    return false;
  }

  // Classify every elementary segment into boundary half-edges (interior strictly on LEFT)
  const outAdj = new Map();
  const inDegree = new Map();
  const coordByKey = new Map();

  function addDirectedEdge(fromK, fromX, fromY, toK, toX, toY) {
    coordByKey.set(fromK, [fromX, fromY]);
    coordByKey.set(toK, [toX, toY]);
    let list = outAdj.get(fromK);
    if (!list) {
      list = [];
      outAdj.set(fromK, list);
    }
    list.push({ to: toK, used: false, angle: Math.atan2(toY - fromY, toX - fromX) });
    inDegree.set(toK, (inDegree.get(toK) || 0) + 1);
  }

  for (let i = 0; i < elems.length; i++) {
    const e = elems[i];
    const dx = e.vx - e.ux;
    const dy = e.vy - e.uy;
    const len = Math.hypot(dx, dy);
    if (len < 1e-10) continue;

    const mx = (e.ux + e.vx) * 0.5;
    const my = (e.uy + e.vy) * 0.5;

    // Safe perpendicular offset strictly smaller than clearance to any other elementary segment
    let minClear = Math.min(len * 0.25, 1e-4);
    let minClearSq = minClear * minClear;
    for (let j = 0; j < elems.length; j++) {
      if (j === i) continue;
      const o = elems[j];
      if (
        mx + minClear < o.minX ||
        mx - minClear > o.maxX ||
        my + minClear < o.minY ||
        my - minClear > o.maxY
      ) {
        continue;
      }
      const dSq = distPointToSegSq(mx, my, o.ux, o.uy, o.vx, o.vy);
      if (dSq < minClearSq) {
        minClearSq = dSq;
        minClear = Math.sqrt(dSq);
      }
    }

    const eps = Math.max(1e-10, minClear * 0.35);
    const nx = (-dy / len) * eps;
    const ny = (dx / len) * eps;

    const leftIn = isInUnion(mx + nx, my + ny);
    const rightIn = isInUnion(mx - nx, my - ny);

    if (leftIn && !rightIn) {
      addDirectedEdge(e.ku, e.ux, e.uy, e.kv, e.vx, e.vy);
    } else if (rightIn && !leftIn) {
      addDirectedEdge(e.kv, e.vx, e.vy, e.ku, e.ux, e.uy);
    }
  }

  // Sanity check degree balance
  let unbalanced = 0;
  for (const [k, list] of outAdj.entries()) {
    if ((inDegree.get(k) || 0) !== list.length) unbalanced++;
  }
  if (unbalanced > 0) {
    console.warn(`[dissolve WARNING] ${label}: ${unbalanced} unbalanced vertices`);
  }

  // Trace minimal closed boundary cycles.
  // At multi-degree pinch vertices, pick the sharpest RIGHT turn (largest CW sweep from
  // backward incoming direction) so outer boundaries stay pure and touching sliver holes
  // detach into separate CW rings that get discarded cleanly.
  const TWO_PI = Math.PI * 2;
  const rawCycles = [];

  for (const [startK, edges] of outAdj.entries()) {
    for (let eIdx = 0; eIdx < edges.length; eIdx++) {
      if (edges[eIdx].used) continue;

      const cycle = [startK];
      edges[eIdx].used = true;
      let prevK = startK;
      let curK = edges[eIdx].to;
      let guard = 0;

      while (curK !== startK && guard < 100000) {
        guard++;
        cycle.push(curK);
        const outList = outAdj.get(curK);
        if (!outList) break;

        let chosen = null;
        const prevPt = coordByKey.get(prevK);
        const curPt = coordByKey.get(curK);
        const backAngle = Math.atan2(prevPt[1] - curPt[1], prevPt[0] - curPt[0]);

        let bestSweep = -1;
        for (let k = 0; k < outList.length; k++) {
          const cand = outList[k];
          if (cand.used) continue;
          let cwSweep = (backAngle - cand.angle) % TWO_PI;
          if (cwSweep <= 1e-12) cwSweep += TWO_PI;
          if (cwSweep > bestSweep) {
            bestSweep = cwSweep;
            chosen = cand;
          }
        }
        if (!chosen) break;
        chosen.used = true;
        prevK = curK;
        curK = chosen.to;
      }

      if (curK === startK && cycle.length >= 3) {
        rawCycles.push(cycle);
      }
    }
  }

  // Split any figure-8 cycles at repeated vertices into simple loops
  const simpleRings = [];
  function splitSimple(keyList) {
    const seenIdx = new Map();
    const stack = [];
    for (let i = 0; i < keyList.length; i++) {
      const k = keyList[i];
      if (seenIdx.has(k)) {
        const idx = seenIdx.get(k);
        const sub = stack.splice(idx);
        for (let s = 0; s < sub.length; s++) seenIdx.delete(sub[s]);
        if (sub.length >= 3) simpleRings.push(sub.map((sk) => coordByKey.get(sk)));
      }
      seenIdx.set(k, stack.length);
      stack.push(k);
    }
    if (stack.length >= 3) {
      simpleRings.push(stack.map((sk) => coordByKey.get(sk)));
    }
  }

  for (const c of rawCycles) splitSimple(c);

  // Keep ONLY CCW outer rings (positive signedArea); CW rings are interior sliver gaps/holes!
  const outerRings = [];
  let maxRingArea = 0;
  for (const ring of simpleRings) {
    const a = signedArea(ring);
    if (a > 1e-8) {
      if (a > maxRingArea) maxRingArea = a;
      outerRings.push({ ring, area: a });
    }
  }

  // Drop microscopic sliver fragments (< 0.0004 sq deg when a region has a real mainland > 0.01 sq deg)
  const filtered = outerRings.filter((item) => {
    if (outerRings.length === 1) return true;
    if (maxRingArea > 0.02 && item.area < 0.0004) return false;
    return true;
  });

  // Sort largest polygon first so rings[0] is always the main landmass
  filtered.sort((a, b) => b.area - a.area);

  return filtered.map((item) => {
    const r = item.ring;
    return r.concat([[r[0][0], r[0][1]]]);
  });
}

// ============================================================================
// COORDINATE COMPACTION & SIMPLIFICATION
// ============================================================================

function roundCoord(value, decimals = 2) {
  const scale = decimals === 2 ? 100 : 1000;
  return Math.round(value * scale) / scale;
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

function simplifyLine(points, tolerance) {
  if (points.length <= 2) return points;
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
  const left = simplifyLine(points.slice(0, index + 1), tolerance);
  const right = simplifyLine(points.slice(index), tolerance);
  return left.slice(0, -1).concat(right);
}

function compactRing(rawRing, tolerance, decimals = 2) {
  const rounded = [];
  for (let i = 0; i < rawRing.length; i++) {
    const x = Math.max(-180, Math.min(180, roundCoord(rawRing[i][0], decimals)));
    const y = Math.max(-90, Math.min(90, roundCoord(rawRing[i][1], decimals)));
    const prev = rounded[rounded.length - 1];
    if (!prev || prev[0] !== x || prev[1] !== y) rounded.push([x, y]);
  }
  // Ensure closed
  if (rounded.length >= 3) {
    const first = rounded[0];
    const last = rounded[rounded.length - 1];
    if (first[0] !== last[0] || first[1] !== last[1]) {
      rounded.push([first[0], first[1]]);
    }
  }
  if (rounded.length < 4) return null;

  // For closed ring, split at farthest point from start so Douglas-Peucker preserves shape cleanly
  if (tolerance > 0 && rounded.length > 6) {
    let splitIdx = Math.floor(rounded.length / 2);
    let bestD2 = -1;
    const p0 = rounded[0];
    for (let i = 1; i < rounded.length - 1; i++) {
      const dx = rounded[i][0] - p0[0];
      const dy = rounded[i][1] - p0[1];
      const d2 = dx * dx + dy * dy;
      if (d2 > bestD2) {
        bestD2 = d2;
        splitIdx = i;
      }
    }
    const half1 = simplifyLine(rounded.slice(0, splitIdx + 1), tolerance);
    const half2 = simplifyLine(rounded.slice(splitIdx), tolerance);
    const merged = half1.slice(0, -1).concat(half2);
    if (merged.length >= 4 && Math.abs(signedArea(merged.slice(0, -1))) > 1e-6) {
      return merged;
    }
  }
  if (Math.abs(signedArea(rounded.slice(0, -1))) <= 1e-7) return null;
  return rounded;
}

// Remove hairpin backtracks (A -> B -> A) that can appear after rounding to 2 decimals
function removeHairpins(closedRing) {
  if (closedRing.length < 4) return closedRing;
  let pts = closedRing.slice(0, -1);
  let changed = true;
  while (changed && pts.length >= 3) {
    changed = false;
    const next = [];
    for (let i = 0; i < pts.length; i++) {
      const cur = pts[i];
      const prev = next.length > 0 ? next[next.length - 1] : null;
      if (prev && prev[0] === cur[0] && prev[1] === cur[1]) {
        changed = true;
        continue;
      }
      if (next.length >= 2) {
        const p2 = next[next.length - 2];
        if (p2[0] === cur[0] && p2[1] === cur[1]) {
          next.pop();
          changed = true;
          continue;
        }
      }
      next.push(cur);
    }
    // Wrap-around check
    while (
      next.length >= 3 &&
      next[0][0] === next[next.length - 1][0] &&
      next[0][1] === next[next.length - 1][1]
    ) {
      next.pop();
      changed = true;
    }
    pts = next;
  }
  if (pts.length < 3) return null;
  return pts.concat([[pts[0][0], pts[0][1]]]);
}

function polygonsOf(geometry) {
  if (!geometry) return [];
  if (geometry.type === 'Polygon') return [geometry.coordinates];
  if (geometry.type === 'MultiPolygon') return geometry.coordinates;
  return [];
}

// ============================================================================
// MAIN PIPELINE
// ============================================================================

const raw = JSON.parse(fs.readFileSync(inputPath, 'utf8'));
let sourceProvinces = [];

if (Array.isArray(raw.features)) {
  // Raw Natural Earth GeoJSON input
  for (const feature of raw.features) {
    const props = feature.properties ?? {};
    const iso2 = typeof props.iso_a2 === 'string' && props.iso_a2.length === 2 ? props.iso_a2 : '';
    const name = props.name_it || props.name || props.name_en || 'Provincia';
    const rings = [];
    for (const polygon of polygonsOf(feature.geometry)) {
      const outer = polygon?.[0];
      if (!outer || outer.length < 4) continue;
      rings.push(outer);
    }
    if (rings.length === 0) continue;
    sourceProvinces.push({
      id: props.iso_3166_2 || props.adm1_code || `${iso2}-${sourceProvinces.length}`,
      name,
      iso2,
      rings,
    });
  }
} else if (Array.isArray(raw.provinces)) {
  sourceProvinces = raw.provinces;
} else {
  console.error('Unsupported input format: expected GeoJSON FeatureCollection or { provinces: [...] }');
  process.exit(1);
}

// Group provinces by iso2
const byIso2 = new Map();
for (const p of sourceProvinces) {
  let list = byIso2.get(p.iso2);
  if (!list) {
    list = [];
    byIso2.set(p.iso2, list);
  }
  list.push(p);
}

const outProvinces = [];
const mergeReport = [];

for (const [iso2, list] of byIso2.entries()) {
  // Antarctica (strictly south of -60° lat, completely outside Miller [-58°, +78°] map)
  if (iso2 === 'AQ') continue;

  if (REGION_GROUPS[iso2]) {
    const groups = REGION_GROUPS[iso2];
    const memberToGroup = new Map();
    for (const g of groups) {
      for (const m of g.members) memberToGroup.set(m, g.id);
    }

    const buckets = new Map();
    for (const g of groups) buckets.set(g.id, { spec: g, rings: [], inArea: 0, memberCount: 0 });

    const unmapped = [];
    for (const p of list) {
      const gid = memberToGroup.get(p.id);
      if (!gid) {
        unmapped.push(`${p.id}|${p.name}`);
        continue;
      }
      const bucket = buckets.get(gid);
      const memberIdx = bucket.memberCount++;
      for (const r of p.rings) {
        bucket.rings.push({ ring: r, memberIdx });
        bucket.inArea += Math.abs(signedArea(r.slice(0, -1)));
      }
    }

    if (unmapped.length > 0) {
      console.error(`[ERROR] Unmapped ${iso2} provinces: ${unmapped.join(', ')}`);
      process.exit(1);
    }

    let mergedCount = 0;
    for (const g of groups) {
      const bucket = buckets.get(g.id);
      if (bucket.rings.length === 0) {
        console.warn(`[WARN] Empty group ${iso2}/${g.name} (${g.id})`);
        continue;
      }
      const dissolved = dissolveRings(bucket.rings, `${iso2}:${g.name}`);
      const outArea = dissolved.reduce((s, r) => s + Math.abs(signedArea(r.slice(0, -1))), 0);
      const areaRatio = bucket.inArea > 0 ? outArea / bucket.inArea : 1;
      if (areaRatio < 0.9 || areaRatio > 1.1) {
        console.warn(
          `[AREA CHECK] ${iso2}:${g.name} inArea=${bucket.inArea.toFixed(4)} outArea=${outArea.toFixed(4)} ratio=${areaRatio.toFixed(3)}`
        );
      }

      // Mild simplification (0.012°) + 2-decimal precision keeps regional borders razor-sharp
      const compactedRings = [];
      for (const r of dissolved) {
        const c = compactRing(r, 0.012, 2);
        const h = c ? removeHairpins(c) : null;
        if (h && h.length >= 4) compactedRings.push(h);
      }
      if (compactedRings.length === 0 && dissolved.length > 0) {
        // Fallback for very small territories (e.g., Ceuta, Melilla, Bruxelles)
        const c = compactRing(dissolved[0], 0, 3);
        if (c && c.length >= 4) compactedRings.push(c);
      }

      if (compactedRings.length > 0) {
        outProvinces.push({
          id: g.id,
          name: g.name,
          iso2,
          rings: compactedRings,
        });
        mergedCount++;
      }
    }

    mergeReport.push(`${iso2}: ${list.length} -> ${mergedCount}`);
    continue;
  }

  if (DISSOLVE_WHOLE_COUNTRY[iso2]) {
    const spec = DISSOLVE_WHOLE_COUNTRY[iso2];
    const allRings = [];
    for (let mIdx = 0; mIdx < list.length; mIdx++) {
      for (const r of list[mIdx].rings) allRings.push({ ring: r, memberIdx: mIdx });
    }
    const dissolved = dissolveRings(allRings, `${iso2}:${spec.name}`);
    const compactedRings = [];
    for (const r of dissolved) {
      const c = compactRing(r, 0.015, 2);
      const h = c ? removeHairpins(c) : null;
      if (h && h.length >= 4) compactedRings.push(h);
    }
    if (compactedRings.length > 0) {
      outProvinces.push({
        id: spec.id,
        name: spec.name,
        iso2,
        rings: compactedRings,
      });
    }
    mergeReport.push(`${iso2}: ${list.length} -> 1`);
    continue;
  }

  // All other countries: keep authentic existing regions, compact coordinates & prune microscopic arctic rock islets
  for (const p of list) {
    // Filter out rings completely outside rendered Miller latitudes (< -60° or > 82°)
    const validRings = [];
    let maxArea = 0;
    for (const r of p.rings) {
      const [minLon, minLat, maxLon, maxLat] = ringBBox(r);
      if (maxLat < -60) continue;
      // High-latitude simplification tolerance (above 60°N lon degrees are much narrower physically)
      const avgLat = (minLat + maxLat) * 0.5;
      const tol = Math.abs(avgLat) > 64 ? 0.04 : 0.02;
      const c = compactRing(r, tol, 2);
      const h = c ? removeHairpins(c) : null;
      if (!h || h.length < 4) continue;
      const area = Math.abs(signedArea(h.slice(0, -1)));
      if (area > maxArea) maxArea = area;
      validRings.push({ ring: h, area, minLon, maxLon });
    }

    if (validRings.length === 0) continue;

    // For multi-island regions with a large landmass, drop tiny < 0.004 sq deg uninhabited islets
    const kept = validRings
      .filter((item) => {
        if (validRings.length === 1) return true;
        if (maxArea > 0.15 && item.area < 0.004) return false;
        return true;
      })
      .sort((a, b) => b.area - a.area)
      .map((item) => item.ring);

    if (kept.length === 0) continue;
    outProvinces.push({
      id: p.id,
      name: p.name,
      iso2: p.iso2,
      rings: kept,
    });
  }
}

const payload = JSON.stringify({
  source: 'Natural Earth 10m admin-1 (dissolved to real-world regions), public domain',
  provinces: outProvinces,
});

fs.writeFileSync(outputPath, payload);

const sizeKB = (Buffer.byteLength(payload, 'utf8') / 1024).toFixed(1);
console.log(`Merged: ${mergeReport.join(', ')}`);
console.log(`Wrote ${outProvinces.length} regions (${sizeKB} KB) to ${outputPath}`);
