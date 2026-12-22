import { MapMode, Nation } from '../engine/types';

export interface RGB {
  r: number;
  g: number;
  b: number;
}

/**
 * Authentic Hearts of Iron IV / Paradox grand-strategy cartographic palette.
 * Muted, desaturated military-atlas tones (low-to-medium saturation, warm-earthy & steel-slate balance)
 * designed to blend over physical terrain relief without neon/arcade glare.
 */
export const HOI4_COUNTRY_COLORS: Record<string, string> = {
  // Western & Central Europe (classic HOI4 identities)
  '380': '#55704e', // Italia — olive-sage green
  '276': '#585f66', // Germania — iconic Feldgrau / charcoal slate
  '250': '#496380', // Francia — horizon steel-blue
  '826': '#8c5358', // Regno Unito — muted colonial brick-rose
  '724': '#967c4b', // Spagna — dusty Castilian ochre
  '620': '#4b6852', // Portogallo — dark muted pine
  '528': '#956d49', // Paesi Bassi — muted Dutch rust-ochre
  '056': '#8e825a', // Belgio — dusty khaki
  '442': '#6a7c82', // Lussemburgo — muted slate
  '756': '#854e4b', // Svizzera — muted alpine garnet
  '040': '#8e857a', // Austria — warm imperial stone-parchment
  '203': '#527078', // Repubblica Ceca — Bohemian slate-teal
  '703': '#697c84', // Slovacchia — cool stone-blue
  '616': '#8a5d67', // Polonia — iconic HOI4 dusty rose-mauve
  '348': '#7e6348', // Ungheria — warm walnut-ochre
  '642': '#8e814a', // Romania — muted Danubian ochre
  '100': '#5d7052', // Bulgaria — Balkan moss-olive
  '300': '#5a768c', // Grecia — muted Aegean blue-grey
  '372': '#557555', // Irlanda — muted emerald-moss
  '191': '#677482', // Croazia — Adriatic slate
  '705': '#5d7674', // Slovenia — alpine teal-grey
  '688': '#6d6272', // Serbia — dusty plum-slate
  '070': '#77715f', // Bosnia — muted stone-olive
  '008': '#7d4f50', // Albania — muted terracotta
  '807': '#85775c', // Macedonia del Nord — warm khaki
  '499': '#646e5e', // Montenegro — muted sage
  '498': '#7c7858', // Moldavia — dusty olive-ochre
  '196': '#8a7a5c', // Cipro — Mediterranean sand

  // Northern Europe & Baltics
  '752': '#4a647d', // Svezia — Nordic steel-blue
  '578': '#7a5259', // Norvegia — muted fjord burgundy
  '246': '#828c92', // Finlandia — winter frost-grey
  '208': '#805751', // Danimarca — muted Baltic brick
  '352': '#6b7e8a', // Islanda — cold basalt-blue
  '233': '#5c7280', // Estonia — Baltic slate
  '428': '#7a5458', // Lettonia — muted carmine-brown
  '440': '#7d734f', // Lituania — muted amber-olive

  // Eastern Europe & Eurasia
  '643': '#7c433f', // Russia — iconic HOI4 deep muted crimson-terracotta
  '804': '#8e804c', // Ucraina — steppe wheat-ochre
  '112': '#647256', // Bielorussia — muted forest-khaki
  '268': '#7e5a56', // Georgia — Caucasus clay
  '051': '#826a52', // Armenia — highland ochre
  '031': '#526f73', // Azerbaigian — Caspian teal-slate
  '398': '#737d6b', // Kazakistan — steppe sage-grey
  '860': '#627670', // Uzbekistan — muted turquoise-slate
  '795': '#7f785c', // Turkmenistan — desert khaki
  '417': '#846b57', // Kirghizistan — mountain bronze
  '762': '#76675a', // Tagikistan — Pamir stone

  // Middle East & North Africa
  '792': '#907d67', // Turchia — iconic HOI4 Anatolian warm taupe-sand
  '364': '#5d6e5a', // Iran — muted Persian cypress-green
  '368': '#827359', // Iraq — Mesopotamian tan
  '760': '#7b6557', // Siria — Levantine clay
  '682': '#526c53', // Arabia Saudita — muted desert olive-green
  '784': '#64756c', // Emirati Arabi Uniti — muted Gulf jade-slate
  '634': '#7a585e', // Qatar — muted maroon-slate
  '414': '#6e7b7a', // Kuwait — coastal slate
  '512': '#846858', // Oman — warm terracotta
  '887': '#7b6350', // Yemen — dry umber
  '400': '#867863', // Giordania — sandstone
  '376': '#567087', // Israele — muted Mediterranean blue
  '422': '#7d625a', // Libano — cedar clay
  '818': '#8f7f5c', // Egitto — Nile parchment-ochre
  '434': '#6b755c', // Libia — muted olive-sand
  '788': '#825d53', // Tunisia — muted Carthage rust
  '012': '#62735c', // Algeria — muted Atlas sage
  '504': '#855a4e', // Marocco — muted Maghreb terracotta
  '729': '#7f6e59', // Sudan — Sahel taupe

  // Sub-Saharan Africa
  '710': '#556e57', // Sudafrica — Cape muted olive
  '566': '#4f6c53', // Nigeria — West African forest-olive
  '231': '#6e7250', // Etiopia — highland olive-ochre
  '404': '#7c5f53', // Kenya — savanna rust
  '834': '#5a7368', // Tanzania — muted slate-teal
  '180': '#6b7556', // RD del Congo — basin olive
  '024': '#7e5a50', // Angola — muted terracotta
  '508': '#69725a', // Mozambico — muted moss
  '288': '#877850', // Ghana — Ashanti ochre
  '384': '#876d4f', // Costa d'Avorio — warm amber-tan
  '686': '#657559', // Senegal — Sahel sage
  '450': '#7d6558', // Madagascar — red-earth clay
  '516': '#857761', // Namibia — desert stone
  '072': '#62757e', // Botswana — Kalahari slate
  '716': '#776c52', // Zimbabwe — dry ochre
  '894': '#5f7359', // Zambia — woodland sage
  '706': '#5b727d', // Somalia — coastal slate-blue
  '466': '#84785a', // Mali — Sahara sand
  '562': '#897358', // Niger — Sahel ochre
  '148': '#796f5b', // Ciad — arid taupe
  '120': '#5c7056', // Camerun — equatorial olive

  // Americas
  '840': '#47637f', // Stati Uniti — iconic HOI4 US steel-blue
  '124': '#855853', // Canada — iconic HOI4 Dominion muted russet
  '484': '#536e53', // Messico — iconic HOI4 Mexican olive-sage
  '076': '#4a6b4b', // Brasile — iconic HOI4 Brazilian forest-olive
  '032': '#5a768a', // Argentina — muted Rio de la Plata slate-blue
  '152': '#7d5652', // Cile — Andean rust
  '170': '#8c7e4e', // Colombia — muted gold-ochre
  '604': '#866a55', // Perù — terracotta-ochre
  '862': '#6c6a50', // Venezuela — muted olive-drab
  '218': '#7f7854', // Ecuador — highland ochre
  '068': '#6c7356', // Bolivia — altiplano olive
  '600': '#62717a', // Paraguay — river slate
  '858': '#687e8a', // Uruguay — muted coastal blue
  '192': '#5b737c', // Cuba — Caribbean slate
  '304': '#7c878d', // Groenlandia — Arctic stone-grey

  // Asia & Oceania
  '156': '#947c4b', // Cina — iconic HOI4 warm muted ochre-gold (distinct from Russia's crimson!)
  '356': '#8c6b52', // India — muted warm terracotta-sand
  '392': '#957b77', // Giappone — iconic HOI4 muted dusty rose-parchment
  '410': '#546f85', // Corea del Sud — muted steel-blue
  '408': '#784b4b', // Corea del Nord — dark brick
  '158': '#5c7485', // Taiwan — Formosa slate
  '586': '#516d56', // Pakistan — muted Indus green
  '050': '#587462', // Bangladesh — Bengal sage
  '004': '#7b6c5a', // Afghanistan — Hindu Kush stone
  '360': '#7f5b52', // Indonesia — archipelago terracotta
  '704': '#7c5c4e', // Vietnam — muted cinnabar-brown
  '764': '#646e7c', // Thailandia — muted Siam slate
  '458': '#787154', // Malesia — muted khaki-ochre
  '608': '#776d5b', // Filippine — warm parchment-taupe
  '104': '#6e7355', // Myanmar — muted teak-olive
  '496': '#6c7461', // Mongolia — steppe sage
  '036': '#826556', // Australia — iconic HOI4 muted Outback russet-tan
  '554': '#5d7369', // Nuova Zelanda — muted Tasman slate-green
  '598': '#726a57', // Papua Nuova Guinea — highland olive-tan
};

/**
 * 16 desaturated military-cartographic tones for minor nations without explicit entries.
 */
export const HOI4_MINOR_PALETTE: string[] = [
  '#5a6f5e',
  '#5d7180',
  '#877858',
  '#7d5d5b',
  '#6c745c',
  '#756975',
  '#856c54',
  '#597272',
  '#7c765a',
  '#686f78',
  '#846258',
  '#617464',
  '#786e60',
  '#636d7d',
  '#7f7254',
  '#706163',
];

/**
 * Shared war-room / HOI4 map aesthetic tokens.
 */
export const HOI4_MAP_COLORS = {
  oceanDeep: '#182430',
  oceanMid: '#1f2f3e',
  oceanShallow: '#2b4254',
  oceanCoastGlow: '#365266',
  terrainNeutral: '#5c6158',
  borderDark: '#13171d',
  borderCoast: '#0f141a',
  borderPlayer: '#d6be86',
  borderSelected: '#e5d5a8',
  borderHover: '#ebe4d1',
  graticule: 'rgba(170, 190, 206, 0.08)',
  graticuleMajor: 'rgba(196, 182, 146, 0.14)',
  labelFill: '#e8e2d2',
  labelStroke: 'rgba(12, 16, 20, 0.88)',
  capitalGold: '#d8bc78',
  tradeRoute: '#7aa0b8',
  energyRoute: '#c49b56',
  warRoute: '#b84b4b',
  unrestRing: '#c4934a',
};

function hashIso(isoNum: string): number {
  let h = 2166136261;
  for (let i = 0; i < isoNum.length; i++) {
    h ^= isoNum.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return Math.abs(h);
}

export function hexToRgb(hex: string): RGB {
  const clean = hex.replace('#', '');
  const full =
    clean.length === 3
      ? clean
          .split('')
          .map((c) => c + c)
          .join('')
      : clean;
  const num = parseInt(full, 16);
  if (!Number.isFinite(num)) return { r: 92, g: 98, b: 96 };
  return {
    r: (num >> 16) & 255,
    g: (num >> 8) & 255,
    b: num & 255,
  };
}

export function rgbToHex({ r, g, b }: RGB): string {
  const clamp = (v: number) => Math.max(0, Math.min(255, Math.round(v)));
  return (
    '#' +
    ((1 << 24) | (clamp(r) << 16) | (clamp(g) << 8) | clamp(b))
      .toString(16)
      .slice(1)
  );
}

export function lerpRgb(a: RGB, b: RGB, t: number): RGB {
  const k = Math.max(0, Math.min(1, t));
  return {
    r: a.r + (b.r - a.r) * k,
    g: a.g + (b.g - a.g) * k,
    b: a.b + (b.b - a.b) * k,
  };
}

export function scaleRgb(c: RGB, factor: number): RGB {
  return {
    r: Math.max(0, Math.min(255, c.r * factor)),
    g: Math.max(0, Math.min(255, c.g * factor)),
    b: Math.max(0, Math.min(255, c.b * factor)),
  };
}

/**
 * Resolves the authentic HOI4 political base color for any country ISO code.
 * Always produces a muted, desaturated military-atlas tone even when loading legacy saves.
 */
export function getHoi4BaseColor(isoNum: string): string {
  const mapped = HOI4_COUNTRY_COLORS[isoNum];
  if (mapped) return mapped;
  return HOI4_MINOR_PALETTE[hashIso(isoNum) % HOI4_MINOR_PALETTE.length];
}

function lerpStops(value: number, stops: Array<[number, RGB]>): RGB {
  if (value <= stops[0][0]) return { ...stops[0][1] };
  for (let i = 0; i < stops.length - 1; i++) {
    const [v0, c0] = stops[i];
    const [v1, c1] = stops[i + 1];
    if (value <= v1) {
      const t = (value - v0) / Math.max(1e-6, v1 - v0);
      return lerpRgb(c0, c1, t);
    }
  }
  return { ...stops[stops.length - 1][1] };
}

// Sober, muted HOI4-grade data mode ramps (high legibility without neon glare)
const GDP_STOPS: Array<[number, RGB]> = [
  [1500, hexToRgb('#3d424a')],
  [5500, hexToRgb('#4a5968')],
  [15000, hexToRgb('#506d68')],
  [30000, hexToRgb('#6b7b57')],
  [48000, hexToRgb('#948450')],
  [72000, hexToRgb('#b39a5c')],
];

const ENERGY_STOPS: Array<[number, RGB]> = [
  [0.8, hexToRgb('#853d3d')],
  [0.92, hexToRgb('#995248')],
  [0.97, hexToRgb('#9c7b48')],
  [1.02, hexToRgb('#7f804e')],
  [1.08, hexToRgb('#547558')],
  [1.25, hexToRgb('#4c7a62')],
];

const STABILITY_STOPS: Array<[number, RGB]> = [
  [25, hexToRgb('#853d3d')],
  [45, hexToRgb('#995748')],
  [60, hexToRgb('#997d4b')],
  [76, hexToRgb('#5c7858')],
  [92, hexToRgb('#4d735b')],
];

const INFLATION_STOPS: Array<[number, RGB]> = [
  [1.2, hexToRgb('#507358')],
  [2.6, hexToRgb('#657856')],
  [4.2, hexToRgb('#96804a')],
  [6.0, hexToRgb('#9c6644')],
  [8.5, hexToRgb('#8f4644')],
  [14.0, hexToRgb('#733336')],
];

const DIP_PLAYER = hexToRgb('#4f7856'); // HOI4 Diplomacy green for own nation
const DIP_ALLY = hexToRgb('#4a6987'); // Muted steel-blue for allies
const DIP_FRIEND = hexToRgb('#5c7a65'); // Dusty sage for friendly nations
const DIP_NEUTRAL = hexToRgb('#61666b'); // Warm stone-grey for neutral nations
const DIP_HOSTILE = hexToRgb('#8f5c44'); // Muted rust-ochre for sanctions / hostile
const DIP_WAR = hexToRgb('#8e3b3d'); // Deep military crimson for war enemies

export interface Hoi4NationTint {
  /** Interior wash RGB */
  fill: RGB;
  /** Stronger darker inner border ribbon RGB (HOI4 signature border band) */
  band: RGB;
  /** Whether diagonal war hatching should be overlaid */
  isAtWar: boolean;
}

/**
 * Computes the muted HOI4 interior wash + signature inner border ribbon color
 * for any country in any map mode. Shared across 2D HOI4 Map & 3D Globe.
 */
export function resolveHoi4NationTint(
  isoNum: string,
  nation: Nation | undefined,
  player: Nation | undefined,
  mapMode: MapMode,
  isPlayer: boolean,
  warEnemies: Set<string>,
  controllerNation?: Nation
): Hoi4NationTint {
  if (!nation) {
    const neutral = hexToRgb(HOI4_MAP_COLORS.terrainNeutral);
    return {
      fill: neutral,
      band: scaleRgb(neutral, 0.78),
      isAtWar: false,
    };
  }

  let base: RGB;
  const atWar = warEnemies.has(isoNum);

  switch (mapMode) {
    case 'political': {
      const heldByOther = Boolean(controllerNation && controllerNation.isoNum !== isoNum);
      base = hexToRgb(getHoi4BaseColor(heldByOther && controllerNation ? controllerNation.isoNum : isoNum));
      if (isPlayer || controllerNation?.isoNum === player?.isoNum) {
        // Subtle refinement so the player's territory reads crisply without looking neon
        base = lerpRgb(base, { r: 215, g: 205, b: 175 }, 0.08);
      }
      break;
    }

    case 'gdp': {
      const gdpPerCapita = (nation.gdpB * 1000) / Math.max(0.05, nation.populationM);
      base = lerpStops(gdpPerCapita, GDP_STOPS);
      break;
    }

    case 'energy': {
      base = lerpStops(nation.energyReserveRatio, ENERGY_STOPS);
      break;
    }

    case 'stability': {
      const composite = Math.max(
        0,
        Math.min(100, nation.stabilityPct * 0.65 + (100 - nation.unrestPct) * 0.35)
      );
      base = lerpStops(composite, STABILITY_STOPS);
      break;
    }

    case 'diplomacy': {
      if (isPlayer) {
        base = { ...DIP_PLAYER };
      } else if (atWar) {
        base = { ...DIP_WAR };
      } else if (
        player &&
        (player.sanctionsAgainst.includes(isoNum) || player.sanctionedBy.includes(isoNum))
      ) {
        base = { ...DIP_HOSTILE };
      } else if (player && nation.alliances.some((a) => player.alliances.includes(a))) {
        base = { ...DIP_ALLY };
      } else {
        const rel = player?.relations[isoNum] ?? 0;
        if (rel >= 22) {
          const t = Math.max(0, Math.min(0.45, (55 - rel) / 55));
          base = lerpRgb(DIP_FRIEND, DIP_NEUTRAL, t);
        } else if (rel <= -22) {
          const t = Math.max(0, Math.min(0.65, (-rel - 22) / 78));
          base = lerpRgb(DIP_HOSTILE, DIP_WAR, t);
        } else {
          base = { ...DIP_NEUTRAL };
        }
      }
      break;
    }

    case 'inflation': {
      base = lerpStops(nation.inflationPct, INFLATION_STOPS);
      break;
    }
  }

  // HOI4 inner border band is richer & slightly deeper than the translucent interior wash
  const band = scaleRgb(base, 0.65);
  return { fill: base, band, isAtWar: atWar };
}
