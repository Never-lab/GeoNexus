import {
  MinistryId,
  Nation,
  PoliticalParty,
  Politician,
  PoliticianTraitId,
  PortraitSpec,
} from '../engine/types';

// ============================================================================
// MINISTRY METADATA & ORDER
// ============================================================================

export interface MinistryMeta {
  id: MinistryId;
  label: string;
  shortLabel: string;
  description: string;
  primaryImpact: string;
  iconKey: string;
}

export const MINISTRY_ORDER: MinistryId[] = [
  'head_of_government',
  'economy',
  'foreign',
  'defense',
  'interior',
  'energy',
  'health',
  'justice',
  'intelligence',
];

export const MINISTRY_META: Record<MinistryId, MinistryMeta> = {
  head_of_government: {
    id: 'head_of_government',
    label: 'Capo del Governo',
    shortLabel: 'Premier',
    description:
      'Guida l’indirizzo politico dell’esecutivo, coordina la coalizione parlamentare e rappresenta la nazione nei vertici internazionali.',
    primaryImpact: 'Stabilità, Capitale Politico, Consenso e Voti in Aula',
    iconKey: 'crown',
  },
  economy: {
    id: 'economy',
    label: 'Economia e Finanze',
    shortLabel: 'Economia',
    description:
      'Gestisce il bilancio dello Stato, il debito sovrano, la credibilità sui mercati finanziari e la politica industriale e fiscale.',
    primaryImpact: 'Crescita PIL, Spread Sovrano e Gettito Fiscale',
    iconKey: 'landmark',
  },
  foreign: {
    id: 'foreign',
    label: 'Affari Esteri',
    shortLabel: 'Esteri',
    description:
      'Conduce la diplomazia bilaterale, i negoziati commerciali, le alleanze strategiche e le missioni ministeriali all’estero.',
    primaryImpact: 'Efficacia Diplomatica, Relazioni e Commercio Estero',
    iconKey: 'globe',
  },
  defense: {
    id: 'defense',
    label: 'Difesa',
    shortLabel: 'Difesa',
    description:
      'Sovrintende alle Forze Armate, alla deterrenza strategica, agli accordi militari alleati e alla filiera aerospaziale.',
    primaryImpact: 'Forza Militare, Deterrenza e Stabilità Strategica',
    iconKey: 'shield',
  },
  interior: {
    id: 'interior',
    label: 'Interno e Sicurezza',
    shortLabel: 'Interno',
    description:
      'Garantisce l’ordine pubblico, la gestione delle emergenze civili, la sicurezza territoriale e il dialogo con gli enti locali.',
    primaryImpact: 'Ordine Pubblico, Stabilità e Riduzione Tensioni Sociali',
    iconKey: 'shield-alert',
  },
  energy: {
    id: 'energy',
    label: 'Energia e Transizione',
    shortLabel: 'Energia',
    description:
      'Pianifica la sicurezza elettrica nazionale, i cantieri per nuove centrali, gli accordi sul gas e la decarbonizzazione.',
    primaryImpact: 'Velocità Cantieri Energetici ed Efficienza della Rete',
    iconKey: 'zap',
  },
  health: {
    id: 'health',
    label: 'Salute e Welfare',
    shortLabel: 'Salute',
    description:
      'Amministra il servizio sanitario nazionale, la prevenzione, il welfare pubblico e il sostegno a famiglie e pensionati.',
    primaryImpact: 'Qualità Sanitaria e Consenso Sociale',
    iconKey: 'heart-pulse',
  },
  justice: {
    id: 'justice',
    label: 'Giustizia e Riforme',
    shortLabel: 'Giustizia',
    description:
      'Presidia lo Stato di diritto, l’efficienza dei tribunali, la lotta alla corruzione e le riforme istituzionali.',
    primaryImpact: 'Integrità Istituzionale, Prevenzione Scandali e Legalità',
    iconKey: 'scale',
  },
  intelligence: {
    id: 'intelligence',
    label: 'Intelligence e Cyber',
    shortLabel: 'Intelligence',
    description:
      'Coordina i servizi di sicurezza esterna e interna, la difesa cibernetica delle infrastrutture critiche e il controspionaggio.',
    primaryImpact: 'Controspionaggio, Sicurezza Interna e Protezione da Crisi',
    iconKey: 'eye',
  },
};

// ============================================================================
// POLITICIAN TRAITS METADATA (ALL 14 TRAITS)
// ============================================================================

export interface TraitMeta {
  id: PoliticianTraitId;
  label: string;
  description: string;
  tone: 'positive' | 'mixed' | 'negative';
  effectsSummary: string;
}

export const TRAIT_META: Record<PoliticianTraitId, TraitMeta> = {
  iron_chancellor: {
    id: 'iron_chancellor',
    label: 'Leadership di Ferro',
    description:
      'Impone disciplina alla maggioranza e mantiene la rotta anche nelle crisi parlamentari più acute.',
    tone: 'positive',
    effectsSummary: '+2.2 Stabilità • +6% Voti in Aula • +1.0 CP/mese',
  },
  fiscal_hawk: {
    id: 'fiscal_hawk',
    label: 'Falco dei Conti',
    description:
      'Rigoroso custode dell’equilibrio di bilancio, molto apprezzato dagli investitori internazionali ma poco incline a sussidi.',
    tone: 'mixed',
    effectsSummary: '-12 bps Spread • +1.8% Gettito • -0.6 Consenso',
  },
  charismatic_orator: {
    id: 'charismatic_orator',
    label: 'Oratore Carismatico',
    description:
      'Domina il dibattito pubblico e televisivo, trascinando l’opinione pubblica nei momenti decisivi.',
    tone: 'positive',
    effectsSummary: '+2.0 Consenso • +0.8 CP/mese • +6% Diplomazia',
  },
  diplomatic_envoy: {
    id: 'diplomatic_envoy',
    label: 'Tessitore Diplomatico',
    description:
      'Esperto di negoziati multilaterali con una fitta rete di relazioni nelle cancellerie straniere.',
    tone: 'positive',
    effectsSummary: '+20% Efficacia Diplomatica • -4 bps Spread',
  },
  energy_technocrat: {
    id: 'energy_technocrat',
    label: 'Tecnocrate dell’Energia',
    description:
      'Ingegnere di sistema capace di sbloccare autorizzazioni, reti elettriche e progetti energetici complessi.',
    tone: 'positive',
    effectsSummary: '+14% Velocità Cantieri • +2.5% Efficienza Rete',
  },
  defense_architect: {
    id: 'defense_architect',
    label: 'Architetto della Difesa',
    description:
      'Stratega militare e industriale specializzato in ammodernamento delle forze armate e cooperazione NATO/alleata.',
    tone: 'positive',
    effectsSummary: '+3.5 Forza Militare • +0.8 Stabilità',
  },
  welfare_champion: {
    id: 'welfare_champion',
    label: 'Difensore del Welfare',
    description:
      'Forte radicamento sociale: tutela sanità pubblica, salari e pensioni attenuando il conflitto di piazza.',
    tone: 'positive',
    effectsSummary: '+2.5 Sanità • +1.5 Consenso • -1.8 Tensioni',
  },
  populist_tribune: {
    id: 'populist_tribune',
    label: 'Tribuno Populista',
    description:
      'Linguaggio diretto che scalda le piazze e l’elettorato, ma insospettisce i mercati obbligazionari.',
    tone: 'mixed',
    effectsSummary: '+1.8 Consenso • +4% Voti • +8 bps Spread',
  },
  green_visionary: {
    id: 'green_visionary',
    label: 'Visionario Verde',
    description:
      'Spinge rinnovabili, efficienza industriale e tecnologie pulite con grande presa su giovani e ambientalisti.',
    tone: 'positive',
    effectsSummary: '+2.2% Efficienza Energetica • +8% Cantieri • +0.6 Consenso',
  },
  spymaster: {
    id: 'spymaster',
    label: 'Maestro d’Intelligence',
    description:
      'Veterano degli apparati di sicurezza: previene sabotaggi, disinnesca fughe di notizie e rafforza la sicurezza nazionale.',
    tone: 'positive',
    effectsSummary: '+18% Difesa da Scandali • -2.0 Tensioni • +1.5 Difesa',
  },
  reformist_jurist: {
    id: 'reformist_jurist',
    label: 'Giurista Riformatore',
    description:
      'Profilo di alto rigore costituzionale che accelera la giustizia e rafforza la fiducia nello Stato di diritto.',
    tone: 'positive',
    effectsSummary: '+16% Difesa da Scandali • +1.6 Stabilità • +1.2% Gettito',
  },
  backroom_broker: {
    id: 'backroom_broker',
    label: 'Mediatore di Palazzo',
    description:
      'Abilissimo nel costruire maggioranze trasversali in Aula, ma le sue trattative opache espongono a polemiche.',
    tone: 'mixed',
    effectsSummary: '+10% Voti in Aula • +1.4 CP/mese • +8% Rischio Scandali',
  },
  pragmatic_industrialist: {
    id: 'pragmatic_industrialist',
    label: 'Industriale Pragmatico',
    description:
      'Dialoga con imprese, export e manifattura per tradurre la politica economica in investimenti reali.',
    tone: 'positive',
    effectsSummary: '+0.22% Crescita PIL • +6% Velocità Cantieri',
  },
  controversial_figure: {
    id: 'controversial_figure',
    label: 'Figura Controversa',
    description:
      'Profilo polarizzante spesso al centro di bufere mediatiche: mobilita la base ma erode il consenso generale.',
    tone: 'negative',
    effectsSummary: '-1.6 Consenso • +1.8 Tensioni • +22% Rischio Scandali',
  },
};

// ============================================================================
// IDEOLOGY LABEL DERIVATION (AUTHENTIC 2026 ITALIAN POLITICAL VOCABULARY)
// ============================================================================

export function deriveIdeologyLabel(
  econAxis: number,
  socialAxis: number,
  greenAxis: number
): string {
  const absEcon = Math.abs(econAxis);
  const absSocial = Math.abs(socialAxis);
  const absGreen = Math.abs(greenAxis);

  if (absEcon <= 0.16 && absSocial <= 0.16 && absGreen <= 0.22) {
    return 'Tecnocrate Indipendente';
  }

  // Green Left / Radical Eco-Socialism
  if (econAxis <= -0.55 && greenAxis >= 0.65) {
    return 'Sinistra Ecologista';
  }

  // Populist / Civic Left
  if (econAxis <= -0.48 && socialAxis > -0.4 && socialAxis < 0.25) {
    return 'Movimento Civico-Populista';
  }

  // Social Democratic / Progressive Center-Left
  if (econAxis <= -0.2 && socialAxis <= -0.25) {
    return econAxis <= -0.62 ? 'Sinistra Progressista' : 'Centrosinistra Socialdemocratico';
  }

  // Left-Conservative / State-Directed Populism
  if (econAxis <= -0.25 && socialAxis >= 0.25) {
    return 'Socialismo Nazional-Statale';
  }

  // Sovereignist Right / National Conservatism
  if (socialAxis >= 0.68 && greenAxis <= -0.42) {
    return 'Conservatorismo Sovranista';
  }

  if (socialAxis >= 0.55 && econAxis >= 0.2) {
    return 'Destra Nazionale Conservatrice';
  }

  // Traditionalist / Institutional Conservative
  if (socialAxis >= 0.58) {
    return 'Conservatorismo Istituzionale';
  }

  // Liberal Center-Right
  if (econAxis >= 0.42 && socialAxis >= 0.05) {
    return 'Centro-Destra Liberale';
  }

  // Pro-Market Reformist / European Center
  if (econAxis >= 0.18 && socialAxis < 0.05) {
    return 'Centro Riformista Europeo';
  }

  // Green Centrism / Progressive Center
  if (greenAxis >= 0.5) {
    return 'Centro Ecologista Riformista';
  }

  if (socialAxis <= -0.25) {
    return 'Liberalismo Progressista';
  }

  return 'Centro Moderato Pragmatico';
}

// ============================================================================
// DETERMINISTIC HASH & RNG HELPERS
// ============================================================================

function hashString(input: string): number {
  let h = 2166136261;
  for (let i = 0; i < input.length; i++) {
    h ^= input.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return h >>> 0;
}

function seededFloat(seed: string, salt: number): number {
  const h = hashString(`${seed}:${salt}`);
  return (h % 100000) / 100000;
}

function seededInt(seed: string, salt: number, min: number, max: number): number {
  if (max <= min) return min;
  const h = hashString(`${seed}:${salt}`);
  return min + (h % (max - min + 1));
}

function seededPick<T>(seed: string, salt: number, items: readonly T[]): T {
  const idx = hashString(`${seed}:${salt}`) % items.length;
  return items[idx];
}

function clamp(v: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, v));
}

// ============================================================================
// CULTURAL POOLS FOR DETERMINISTIC PROCEDURAL GENERATION (ALL ~173 NATIONS)
// ============================================================================

type CultureKey =
  | 'italy'
  | 'france'
  | 'germanic'
  | 'anglo'
  | 'hispanic'
  | 'lusophone'
  | 'slavic_east'
  | 'nordic'
  | 'arabic_mena'
  | 'persian_central'
  | 'israel'
  | 'turkey'
  | 'east_asia'
  | 'japan'
  | 'south_asia'
  | 'subsaharan_africa';

interface CulturePool {
  maleFirst: string[];
  femaleFirst: string[];
  lastNames: string[];
  cities: string[];
  skinTones: string[];
  hairColors: string[];
  bgTones: string[];
  suitColors: string[];
  tieColors: string[];
}

const CULTURE_POOLS: Record<CultureKey, CulturePool> = {
  italy: {
    maleFirst: [
      'Alessandro', 'Lorenzo', 'Matteo', 'Marco', 'Davide', 'Edoardo', 'Filippo',
      'Claudio', 'Tommaso', 'Riccardo', 'Stefano', 'Federico', 'Andrea', 'Nicola', 'Paolo', 'Luca',
    ],
    femaleFirst: [
      'Chiara', 'Elena', 'Alessia', 'Giulia', 'Sofia', 'Beatrice', 'Valeria',
      'Federica', 'Silvia', 'Marta', 'Francesca', 'Camilla', 'Laura', 'Veronica', 'Ilaria', 'Elisa',
    ],
    lastNames: [
      'Bellini', 'Conti', 'Rinaldi', 'Valeri', 'Ferri', 'Marchetti', 'Ferraro',
      'Galli', 'Sarti', 'Santoro', 'Barone', 'Pellegrini', 'Lombardi', 'Greco',
      'Cattaneo', 'Fontana', 'Brambilla', 'Morelli', 'Serra', 'Caruso', 'Fabbri', 'Riva',
    ],
    cities: ['Roma', 'Milano', 'Torino', 'Bologna', 'Firenze', 'Napoli', 'Genova', 'Venezia', 'Padova', 'Bari', 'Palermo', 'Trieste'],
    skinTones: ['#f3cfb3', '#ecc09f', '#e5b593', '#f6d8c0'],
    hairColors: ['#2a1f1b', '#3d2c24', '#554136', '#7b7f86', '#1e1a18'],
    bgTones: ['#1b2a41', '#1e3048', '#22344c', '#18263b', '#263245'],
    suitColors: ['#1e293b', '#172554', '#27272a', '#1f2937', '#2c3647'],
    tieColors: ['#1d4ed8', '#991b1b', '#0f766e', '#4338ca', '#b45309', '#334155'],
  },
  france: {
    maleFirst: [
      'Julien', 'Antoine', 'Henri', 'Luc', 'Matthieu', 'Guillaume', 'Sebastien',
      'Benoit', 'Olivier', 'Damien', 'Thierry', 'Romain', 'Nicolas', 'Baptiste',
    ],
    femaleFirst: [
      'Claire', 'Isabelle', 'Camille', 'Amelie', 'Celine', 'Margaux', 'Delphine',
      'Nathalie', 'Pauline', 'Sophie', 'Valerie', 'Helene', 'Audrey', 'Elodie',
    ],
    lastNames: [
      'Moreau', 'Laurent', 'Lefevre', 'Delacroix', 'Garnier', 'Chevalier', 'Mercier',
      'Rousseau', 'Fontaine', 'Marchand', 'Girard', 'Bouchard', 'Vasseur', 'Renard',
      'Gauthier', 'Perrin', 'Clement', 'Dumont',
    ],
    cities: ['Parigi', 'Lione', 'Marsiglia', 'Tolosa', 'Bordeaux', 'Lilla', 'Nantes', 'Strasburgo', 'Nizza', 'Bruxelles'],
    skinTones: ['#f4d4bc', '#ecc3a4', '#dfab84', '#c58c63'],
    hairColors: ['#2c211b', '#4d3729', '#775a3d', '#868b94', '#1d1918'],
    bgTones: ['#1a2942', '#202e4a', '#1b3147', '#252c44'],
    suitColors: ['#1e293b', '#1e1b4b', '#27272a', '#1f2937'],
    tieColors: ['#2563eb', '#be123c', '#0e7490', '#4f46e5', '#334155'],
  },
  germanic: {
    maleFirst: [
      'Friedrich', 'Stefan', 'Lukas', 'Dieter', 'Matthias', 'Tobias', 'Florian',
      'Hendrik', 'Johannes', 'Martin', 'Philipp', 'Christoph', 'Bram', 'Willem',
    ],
    femaleFirst: [
      'Katrin', 'Sabine', 'Hanna', 'Anja', 'Bettina', 'Claudia', 'Miriam',
      'Franziska', 'Birgit', 'Kerstin', 'Petra', 'Susanne', 'Anouk', 'Sanne',
    ],
    lastNames: [
      'Weber', 'Hoffmann', 'Brandt', 'Hartmann', 'Richter', 'Lindner', 'Kraus',
      'Baumann', 'Keller', 'Vogel', 'Berger', 'Seidel', 'Franke', 'Kramer',
      'Albrecht', 'Bauer', 'De Vries', 'Van Dijk', 'Bakker',
    ],
    cities: ['Berlino', 'Monaco di Baviera', 'Amburgo', 'Colonia', 'Francoforte', 'Stoccarda', 'Vienna', 'Zurigo', 'Amsterdam', 'Rotterdam'],
    skinTones: ['#f7dbc6', '#f2ceb4', '#e8be9e', '#f8e0ce'],
    hairColors: ['#4a3728', '#7d6242', '#9c8359', '#8c9199', '#2b221e'],
    bgTones: ['#1c2738', '#233044', '#1e2c3d', '#24293b'],
    suitColors: ['#1f2937', '#18181b', '#1e293b', '#263040'],
    tieColors: ['#1e40af', '#9f1239', '#0f766e', '#ca8a04', '#475569'],
  },
  anglo: {
    maleFirst: [
      'Arthur', 'Nathaniel', 'Raymond', 'Graham', 'Alistair', 'Duncan', 'Oliver',
      'Hugh', 'Edward', 'Malcolm', 'Gavin', 'Callum', 'Trevor', 'Wesley', 'Grant', 'Harrison',
    ],
    femaleFirst: [
      'Margaret', 'Claire', 'Victoria', 'Eleanor', 'Fiona', 'Hannah', 'Catherine',
      'Abigail', 'Caroline', 'Rachel', 'Natalie', 'Evelyn', 'Rebecca', 'Lauren', 'Audrey',
    ],
    lastNames: [
      'Vance', 'Thornton', 'Brooks', 'Holloway', 'Donovan', 'Bennett', 'Mercer',
      'Whitmore', 'Finch', 'Gallagher', 'Caldwell', 'Ashworth', 'Pemberton', 'Sterling',
      'Kensington', 'Fletcher', 'Crawford', 'Hargreaves', 'Preston', 'Sinclair',
    ],
    cities: ['Washington D.C.', 'Boston', 'Chicago', 'Londra', 'Manchester', 'Edimburgo', 'Toronto', 'Vancouver', 'Sydney', 'Melbourne', 'Dublino'],
    skinTones: ['#f5d5be', '#eac0a0', '#d69e72', '#a8714a', '#7c4e31'],
    hairColors: ['#2a1f1b', '#563c28', '#8c6d46', '#9498a1', '#1b1817'],
    bgTones: ['#182842', '#1f2e47', '#26243d', '#1a3140'],
    suitColors: ['#172554', '#1e293b', '#27272a', '#1f2937'],
    tieColors: ['#b91c1c', '#1d4ed8', '#047857', '#4338ca', '#b45309'],
  },
  hispanic: {
    maleFirst: [
      'Alejandro', 'Javier', 'Carlos', 'Diego', 'Mateo', 'Andres', 'Rodrigo',
      'Hector', 'Fernando', 'Gabriel', 'Sergio', 'Ignacio', 'Raul', 'Esteban',
    ],
    femaleFirst: [
      'Lucia', 'Beatriz', 'Valeria', 'Camila', 'Mariana', 'Sofia', 'Carmen',
      'Natalia', 'Isabel', 'Daniela', 'Gabriela', 'Adriana', 'Paula', 'Elena',
    ],
    lastNames: [
      'Navarro', 'Morales', 'Castillo', 'Ortega', 'Serrano', 'Mendoza', 'Vargas',
      'Delgado', 'Herrera', 'Fuentes', 'Salazar', 'Rojas', 'Paredes', 'Campos',
      'Cordero', 'Vega', 'Reyes', 'Guerrero',
    ],
    cities: ['Madrid', 'Barcellona', 'Siviglia', 'Valencia', 'Città del Messico', 'Monterrey', 'Buenos Aires', 'Córdoba', 'Bogotà', 'Santiago', 'Lima'],
    skinTones: ['#edc3a1', '#e0ae86', '#cfa078', '#f2cfb2', '#b8825b'],
    hairColors: ['#1e1917', '#32251f', '#4a372c', '#7d828a'],
    bgTones: ['#1e2b42', '#29273f', '#1c3340', '#272d3d'],
    suitColors: ['#1e293b', '#172554', '#27272a', '#242c3c'],
    tieColors: ['#b91c1c', '#0369a1', '#ca8a04', '#0f766e', '#4f46e5'],
  },
  lusophone: {
    maleFirst: [
      'Henrique', 'Eduardo', 'Rodrigo', 'Tiago', 'Diogo', 'Rafael', 'Marcelo',
      'Gustavo', 'Bernardo', 'Caio', 'Bruno', 'Vitor', 'Joao', 'Duarte',
    ],
    femaleFirst: [
      'Camila', 'Fernanda', 'Mariana', 'Beatriz', 'Ines', 'Carolina', 'Raquel',
      'Juliana', 'Helena', 'Leticia', 'Aline', 'Marta', 'Renata', 'Claudioa',
    ].map((n) => (n === 'Claudioa' ? 'Claudia' : n)),
    lastNames: [
      'Vasconcelos', 'Nogueira', 'Carvalho', 'Teixeira', 'Almeida', 'Ferreira',
      'Oliveira', 'Ribeiro', 'Cavalcanti', 'Mendes', 'Azevedo', 'Barbosa',
      'Correia', 'Monteiro', 'Silveira', 'Batista', 'Cardoso', 'Machado',
    ],
    cities: ['Brasilia', 'San Paolo', 'Rio de Janeiro', 'Belo Horizonte', 'Curitiba', 'Lisbona', 'Porto', 'Coimbra', 'Luanda', 'Maputo'],
    skinTones: ['#e8bc99', '#d6a076', '#b87d52', '#8f5936', '#f0cdb0'],
    hairColors: ['#1b1715', '#342720', '#4f3b2e', '#7f848c'],
    bgTones: ['#18313a', '#1d2d44', '#1b3536', '#242d40'],
    suitColors: ['#1e293b', '#1e2a3a', '#27272a', '#172554'],
    tieColors: ['#047857', '#1d4ed8', '#b45309', '#991b1b', '#0e7490'],
  },
  slavic_east: {
    maleFirst: [
      'Viktor', 'Alexei', 'Sergei', 'Dmitry', 'Nikolai', 'Pavel', 'Oleksandr',
      'Bohdan', 'Taras', 'Maksym', 'Marek', 'Piotr', 'Tomasz', 'Krzysztof', 'Ivan', 'Milan', 'Jan', 'Andrei',
    ],
    femaleFirst: [
      'Iryna', 'Agnieszka', 'Katarzyna', 'Olena', 'Natalia', 'Svetlana', 'Yulia',
      'Monika', 'Petra', 'Zuzana', 'Elena', 'Milena', 'Daria', 'Magdalena', 'Ioana', 'Maja',
    ],
    lastNames: [
      'Volkov', 'Morozov', 'Orlov', 'Sokolov', 'Lebedev', 'Gromov', 'Kovalenko',
      'Savchenko', 'Melnyk', 'Bondarenko', 'Shevchuk', 'Zielinski', 'Kowalski',
      'Nowakowski', 'Wozniak', 'Mazur', 'Novak', 'Horvat', 'Popescu', 'Petrov', 'Dimitrov',
    ],
    cities: ['Mosca', 'San Pietroburgo', 'Kyiv', 'Leopoli', 'Varsavia', 'Cracovia', 'Danzica', 'Praga', 'Budapest', 'Bucarest', 'Sofia', 'Belgrado', 'Atene'],
    skinTones: ['#f6d9c4', '#efcab0', '#e5bc9f', '#f8dfd0'],
    hairColors: ['#2c221d', '#544032', '#7a644b', '#8e939c', '#1f1b19'],
    bgTones: ['#1d263b', '#272438', '#1b2e42', '#262b3b'],
    suitColors: ['#1f2937', '#18181b', '#1e293b', '#27272a'],
    tieColors: ['#991b1b', '#1d4ed8', '#374151', '#0f766e', '#6d28d9'],
  },
  nordic: {
    maleFirst: [
      'Henrik', 'Anders', 'Mikkel', 'Soren', 'Kristian', 'Lars', 'Jonas',
      'Oskar', 'Nils', 'Magnus', 'Eero', 'Matti', 'Kasper', 'Erik',
    ],
    femaleFirst: [
      'Astrid', 'Freja', 'Ingrid', 'Linnea', 'Maja', 'Signe', 'Katri',
      'Sanna', 'Hanna', 'Sofie', 'Nora', 'Ida', 'Tuuli', 'Emilia',
    ],
    lastNames: [
      'Lindqvist', 'Holmberg', 'Sorensen', 'Nystrom', 'Bergstrom', 'Solberg',
      'Halvorsen', 'Korhonen', 'Virtanen', 'Laine', 'Dahl', 'Ekstrom',
      'Vestergaard', 'Ahlstrom', 'Hagen', 'Nieminen',
    ],
    cities: ['Stoccolma', 'Göteborg', 'Oslo', 'Bergen', 'Copenaghen', 'Aarhus', 'Helsinki', 'Tampere', 'Reykjavík'],
    skinTones: ['#f9e0cf', '#f4d5be', '#edd0b8', '#fae4d6'],
    hairColors: ['#8c724c', '#b09668', '#5c4632', '#979ca6', '#3c2e24'],
    bgTones: ['#162b40', '#1c3347', '#1e2d42', '#192a3d'],
    suitColors: ['#1e293b', '#1f2937', '#1e3a5f', '#27272a'],
    tieColors: ['#0284c7', '#0f766e', '#475569', '#1d4ed8', '#b45309'],
  },
  arabic_mena: {
    maleFirst: [
      'Faisal', 'Tariq', 'Khalid', 'Nasser', 'Omar', 'Karim', 'Sami',
      'Youssef', 'Walid', 'Rami', 'Adel', 'Hassan', 'Mansour', 'Zayd', 'Bilal',
    ],
    femaleFirst: [
      'Amira', 'Layla', 'Nadia', 'Salma', 'Rania', 'Dina', 'Yasmin',
      'Farah', 'Huda', 'Lina', 'Samira', 'Mariam', 'Nour', 'Zeinab',
    ],
    lastNames: [
      'Al-Harbi', 'Al-Mansour', 'Al-Dosari', 'Al-Qahtani', 'Al-Zahrani', 'Al-Khatib',
      'Haddad', 'Mansouri', 'El-Sayed', 'Benali', 'Khoury', 'Al-Sabah',
      'Al-Rashid', 'Chakib', 'Farouk', 'Nassar', 'Al-Farsi', 'Zidan',
    ],
    cities: ['Riad', 'Gedda', 'Abu Dhabi', 'Dubai', 'Doha', 'Il Cairo', 'Alessandria', 'Algeri', 'Rabat', 'Casablanca', 'Tunisi', 'Amman'],
    skinTones: ['#dfae84', '#d19b6f', '#c28a5e', '#e7bd97'],
    hairColors: ['#171413', '#29211d', '#6d727a', '#1e1a18'],
    bgTones: ['#163136', '#1e2d3f', '#252a3b', '#18332c'],
    suitColors: ['#1e293b', '#18181b', '#27272a', '#1e3a5f'],
    tieColors: ['#047857', '#b45309', '#991b1b', '#1d4ed8', '#334155'],
  },
  persian_central: {
    maleFirst: [
      'Dariush', 'Farhad', 'Bahram', 'Reza', 'Amirhossein', 'Kaveh', 'Saeed',
      'Nurlan', 'Timur', 'Arman', 'Rustam', 'Azamat', 'Javad', 'Kamran',
    ],
    femaleFirst: [
      'Shirin', 'Parisa', 'Leila', 'Maryam', 'Amina', 'Dinara', 'Madina',
      'Soraya', 'Narges', 'Aigul', 'Zarina', 'Anahita', 'Roya', 'Gulnara',
    ],
    lastNames: [
      'Karimi', 'Naderi', 'Shirazi', 'Rahimi', 'Tehrani', 'Ahmadi', 'Jafari',
      'Suleimenov', 'Nazarbayev-Free', 'Kassymov', 'Alimov', 'Bekturov', 'Mammadov', 'Huseynov', 'Moradi',
    ].map((n) => (n === 'Nazarbayev-Free' ? 'Bekturov' : n)),
    cities: ['Teheran', 'Isfahan', 'Shiraz', 'Astana', 'Almaty', 'Tashkent', 'Baku', 'Samarcanda'],
    skinTones: ['#e4ba96', '#d8a67d', '#c9966d', '#ecc6a4'],
    hairColors: ['#191615', '#2c221d', '#747982'],
    bgTones: ['#173238', '#222b3d', '#1c2f3f', '#243038'],
    suitColors: ['#1f2937', '#18181b', '#1e293b', '#27272a'],
    tieColors: ['#0f766e', '#1e40af', '#9f1239', '#374151', '#a16207'],
  },
  israel: {
    maleFirst: [
      'Yoni', 'Eitan', 'Aviad', 'Doron', 'Omer', 'Noam', 'Gideon',
      'Yael-M', 'Alon', 'Shai', 'Idan', 'Ronen', 'Itai', 'Amir',
    ].map((n) => (n === 'Yael-M' ? 'Nadav' : n)),
    femaleFirst: [
      'Noa', 'Tamar', 'Maya', 'Shira', 'Michal', 'Hila', 'Adi',
      'Dana', 'Roni', 'Yael', 'Orly', 'Lior', 'Tal', 'Ayelet',
    ],
    lastNames: [
      'Shapira', 'Mizrahi', 'Goldberg', 'Carmi', 'Levi', 'Avrahami', 'Dagan',
      'Ben-Ari', 'Katzir', 'Harari', 'Navon', 'Golan', 'Sharon-Free', 'Efrat', 'Talmi',
    ].map((n) => (n === 'Sharon-Free' ? 'Sela' : n)),
    cities: ['Gerusalemme', 'Tel Aviv', 'Haifa', 'Beer Sheva', 'Netanya', 'Herzliya'],
    skinTones: ['#ecc29f', '#dfae87', '#f2cfb2', '#d29d73'],
    hairColors: ['#211b18', '#3c2e25', '#7b8088', '#171413'],
    bgTones: ['#172b47', '#1d324d', '#202e44', '#18273e'],
    suitColors: ['#172554', '#1e293b', '#27272a', '#1f2937'],
    tieColors: ['#2563eb', '#0284c7', '#334155', '#1d4ed8'],
  },
  turkey: {
    maleFirst: [
      'Kemal', 'Burak', 'Murat', 'Hakan', 'Emre', 'Serkan', 'Oguz',
      'Kerem', 'Volkan', 'Sinan', 'Cem', 'Tolga', 'Umut', 'Baris',
    ],
    femaleFirst: [
      'Selin', 'Elif', 'Zeynep', 'Defne', 'Aylin', 'Derya', 'Pinar',
      'Melis', 'Asli', 'Esra', 'Berna', 'Nihan', 'Gamze', 'Ece',
    ],
    lastNames: [
      'Demirci', 'Arslan', 'Yilmaz', 'Kaya', 'Celik', 'Sahin', 'Yildiz',
      'Aydin', 'Ozdemir', 'Kocak', 'Karahan', 'Aksoy', 'Polat', 'Kurtulus', 'Erdem', 'Bozkurt',
    ],
    cities: ['Ankara', 'Istanbul', 'Smirne', 'Bursa', 'Adalia', 'Konya', 'Gaziantep'],
    skinTones: ['#ecc19e', '#e0b088', '#f0cab0', '#d4a076'],
    hairColors: ['#1d1816', '#33261f', '#757a82', '#261e1a'],
    bgTones: ['#2b1e2c', '#1e2a3f', '#272438', '#1e2f3d'],
    suitColors: ['#1f2937', '#18181b', '#1e293b', '#27272a'],
    tieColors: ['#b91c1c', '#1d4ed8', '#0f766e', '#475569', '#b45309'],
  },
  east_asia: {
    maleFirst: [
      'Wei', 'Hao', 'Ming', 'Jian', 'Bo', 'Jun', 'Min-Jun',
      'Seo-Jun', 'Jae-Ho', 'Minh', 'Quang', 'Budi', 'Arif', 'Somchai', 'Rizal',
    ],
    femaleFirst: [
      'Mei-Ling', 'Fang', 'Lin', 'Jing', 'Hui', 'Soo-Jin', 'Ji-Eun',
      'Linh', 'Lan', 'Siti', 'Putri', 'Nadia', 'Siriporn', 'Elena', 'Grace',
    ],
    lastNames: [
      'Chen', 'Lin', 'Zhou', 'Wu', 'Xu', 'Tang', 'Liang', 'Zhao', 'Huang',
      'Park', 'Kim', 'Choi', 'Jung', 'Nguyen', 'Tran', 'Santoso', 'Wijaya', 'Reyes',
    ],
    cities: ['Pechino', 'Shanghai', 'Shenzhen', 'Hangzhou', 'Seul', 'Busan', 'Taipei', 'Hanoi', 'Giacarta', 'Bangkok', 'Manila', 'Kuala Lumpur'],
    skinTones: ['#f1cfb1', '#e8c19e', '#dfb38c', '#f5d9bf'],
    hairColors: ['#141416', '#1f1d1d', '#5c6169'],
    bgTones: ['#261d2b', '#1b293e', '#22283c', '#1c2f3b'],
    suitColors: ['#18181b', '#1e293b', '#1f2937', '#172554'],
    tieColors: ['#b91c1c', '#1d4ed8', '#334155', '#0f766e', '#ca8a04'],
  },
  japan: {
    maleFirst: [
      'Kenji', 'Hiroshi', 'Daiki', 'Shinji', 'Takumi', 'Ren', 'Koji',
      'Masato', 'Satoshi', 'Naoki', 'Yuto', 'Kazuki', 'Akira', 'Tetsuya',
    ],
    femaleFirst: [
      'Haruka', 'Yumi', 'Aoi', 'Keiko', 'Mayumi', 'Sakura', 'Naomi',
      'Rina', 'Ayaka', 'Chihiro', 'Mika', 'Eri', 'Akiko', 'Satomi',
    ],
    lastNames: [
      'Takahashi', 'Watanabe', 'Nakamura', 'Kobayashi', 'Yoshida', 'Yamamoto',
      'Saito', 'Matsumoto', 'Inoue', 'Kimura', 'Hayashi', 'Shimizu', 'Mori', 'Fujita', 'Okada',
    ],
    cities: ['Tokyo', 'Osaka', 'Yokohama', 'Nagoya', 'Sapporo', 'Fukuoka', 'Kyoto', 'Kobe'],
    skinTones: ['#f3d4ba', '#ecc8aa', '#f6dcc6', '#e4bc9a'],
    hairColors: ['#141416', '#211f21', '#696e78'],
    bgTones: ['#1b283d', '#1e2c42', '#23283c', '#182538'],
    suitColors: ['#18181b', '#1e293b', '#1f2937', '#172554'],
    tieColors: ['#1e40af', '#0369a1', '#475569', '#991b1b', '#0f766e'],
  },
  south_asia: {
    maleFirst: [
      'Rajesh', 'Vikramaditya', 'Arjun', 'Siddharth', 'Rohan', 'Nikhil', 'Pranav',
      'Tariq', 'Imran', 'Bilal', 'Kamran', 'Suresh', 'Deepak', 'Anand', 'Farhan',
    ],
    femaleFirst: [
      'Ananya', 'Priya', 'Kavita', 'Meera', 'Neha', 'Sunita', 'Ayesha',
      'Fatima', 'Zoya', 'Roshni', 'Divya', 'Shreya', 'Sadia', 'Nandini',
    ],
    lastNames: [
      'Deshmukh', 'Kulkarni', 'Rao', 'Nair', 'Verma', 'Patel', 'Chatterjee',
      'Menon', 'Kapoor', 'Iyer', 'Malhotra', 'Qureshi', 'Siddiqui', 'Rahman',
      'Chowdhury', 'Senanayake', 'Bhattarai',
    ],
    cities: ['Nuova Delhi', 'Mumbai', 'Bengaluru', 'Pune', 'Chennai', 'Hyderabad', 'Islamabad', 'Lahore', 'Dacca', 'Colombo'],
    skinTones: ['#b97d52', '#a66b43', '#c88f64', '#945c38', '#d39f75'],
    hairColors: ['#141313', '#231e1c', '#6c717a'],
    bgTones: ['#292338', '#1c2c3f', '#292938', '#1b3136'],
    suitColors: ['#1e293b', '#27272a', '#1f2937', '#292524'],
    tieColors: ['#d97706', '#047857', '#1d4ed8', '#991b1b', '#6d28d9'],
  },
  subsaharan_africa: {
    maleFirst: [
      'Kwame', 'Chidi', 'Samuel', 'Tunde', 'Bongani', 'Thabo', 'Juma',
      'Kofi', 'Moussa', 'Ibrahima', 'Jean-Luc', 'Daniel', 'Dawit', 'Tendai', 'Joseph',
    ],
    femaleFirst: [
      'Amina', 'Ngozi', 'Zanele', 'Wanjiku', 'Fatou', 'Aissatou', 'Grace',
      'Naledi', 'Chidinma', 'Mariam', 'Esther', 'Selam', 'Beatrice', 'Mireille', 'Rudo',
    ],
    lastNames: [
      'Okafor', 'Mensah', 'Adeyemi', 'Mbeki', 'Ndlovu', 'Kamau', 'Ochieng',
      'Diallo', 'Traore', 'Ndiaye', 'Tadesse', 'Chikwanda', 'Moyo', 'Kabila-Free',
      'Banda', 'Mwangi', 'Dlamini', 'Balogun',
    ].map((n) => (n === 'Kabila-Free' ? 'Ilunga' : n)),
    cities: ['Lagos', 'Abuja', 'Nairobi', 'Pretoria', 'Johannesburg', 'Addis Abeba', 'Accra', 'Dakar', 'Kinshasa', 'Kampala', 'Dar es Salaam'],
    skinTones: ['#6d4227', '#5a341e', '#7e4f31', '#4d2b18', '#8d5b3b'],
    hairColors: ['#121111', '#1c1918', '#5b5f66'],
    bgTones: ['#17322e', '#1f2c3f', '#262938', '#1d3038'],
    suitColors: ['#1e293b', '#18181b', '#1f2937', '#172554'],
    tieColors: ['#047857', '#ca8a04', '#b91c1c', '#1d4ed8', '#0e7490'],
  },
};

function resolveCulture(isoNum: string, continent: string): CultureKey {
  if (isoNum === '380') return 'italy';
  if (isoNum === '392') return 'japan';
  if (isoNum === '376') return 'israel';
  if (isoNum === '792') return 'turkey';

  const french = new Set(['250', '056', '442', '332', '540', '260']);
  if (french.has(isoNum)) return 'france';

  const germanic = new Set(['276', '040', '756', '528']);
  if (germanic.has(isoNum)) return 'germanic';

  const anglo = new Set(['840', '826', '124', '036', '554', '372', '388', '044', '084', '328', '780', '238']);
  if (anglo.has(isoNum)) return 'anglo';

  const nordic = new Set(['752', '578', '246', '208', '352', '304']);
  if (nordic.has(isoNum)) return 'nordic';

  const lusophone = new Set(['076', '620', '024', '508', '624', '626']);
  if (lusophone.has(isoNum)) return 'lusophone';

  const hispanic = new Set([
    '724', '484', '032', '170', '152', '604', '862', '218', '858', '600',
    '068', '192', '214', '188', '591', '320', '222', '340', '558', '630',
  ]);
  if (hispanic.has(isoNum)) return 'hispanic';

  const arabicMena = new Set([
    '682', '784', '634', '818', '012', '504', '788', '434', '368', '414',
    '512', '400', '422', '760', '887', '275', '729', '478', '732', '262',
  ]);
  if (arabicMena.has(isoNum)) return 'arabic_mena';

  const persianCentral = new Set(['364', '004', '762', '398', '860', '795', '417', '031']);
  if (persianCentral.has(isoNum)) return 'persian_central';

  const southAsia = new Set(['356', '586', '050', '144', '524', '064']);
  if (southAsia.has(isoNum)) return 'south_asia';

  const eastAsia = new Set(['156', '158', '410', '408', '704', '496', '116', '418', '764', '104', '458', '360', '096', '608']);
  if (eastAsia.has(isoNum)) return 'east_asia';

  if (continent === 'Europa' || isoNum === '268' || isoNum === '051') return 'slavic_east';
  if (continent === 'Americhe') return 'hispanic';
  if (continent === 'Asia') return 'east_asia';
  if (continent === 'Oceania') return 'anglo';
  return 'subsaharan_africa';
}

// ============================================================================
// PORTRAIT GENERATOR
// ============================================================================

export function buildPortraitSpec(
  seed: string,
  culture: CultureKey,
  gender: 'M' | 'F',
  age: number,
  uniform = false
): PortraitSpec {
  const pool = CULTURE_POOLS[culture];
  const skinTone = seededPick(seed, 11, pool.skinTones);
  const baseHair = seededPick(seed, 12, pool.hairColors);
  const hairColor = age >= 63 ? '#9ca3af' : age >= 57 && seededFloat(seed, 13) > 0.45 ? '#7c828c' : baseHair;

  const maleStyles: PortraitSpec['hairStyle'][] = [
    'short_part',
    'slick_back',
    'cropped',
    age >= 52 ? 'receding' : 'short_part',
    age >= 56 ? 'silver_classic' : 'slick_back',
  ];
  const femaleStyles: PortraitSpec['hairStyle'][] = [
    'wavy_bob',
    'updo',
    'short_part',
    age >= 56 ? 'silver_classic' : 'wavy_bob',
  ];
  const hairStyle =
    gender === 'F'
      ? seededPick(seed, 14, femaleStyles)
      : seededPick(seed, 14, maleStyles);

  const suitColor = uniform ? '#1c2b22' : seededPick(seed, 15, pool.suitColors);
  const tieColor = uniform ? '#854d0e' : seededPick(seed, 16, pool.tieColors);
  const bgTone = seededPick(seed, 17, pool.bgTones);
  const glasses = seededFloat(seed, 18) < (age >= 54 ? 0.44 : 0.24);

  let beard: PortraitSpec['beard'] = 'none';
  if (gender === 'M') {
    const r = seededFloat(seed, 19);
    const beardBias =
      culture === 'arabic_mena' || culture === 'persian_central' || culture === 'turkey' || culture === 'south_asia'
        ? 0.58
        : culture === 'east_asia' || culture === 'japan'
          ? 0.14
          : 0.34;
    if (r < beardBias * 0.42) beard = 'trimmed';
    else if (r < beardBias * 0.78) beard = 'stubble';
    else if (r < beardBias) beard = 'mustache';
  }

  const ageLines: 0 | 1 | 2 = age >= 60 ? 2 : age >= 48 ? 1 : 0;

  return {
    skinTone,
    hairColor,
    hairStyle,
    suitColor,
    tieColor,
    bgTone,
    glasses,
    beard,
    ageLines,
    uniform: uniform || undefined,
  };
}

// ============================================================================
// ROLE TITLE HELPERS
// ============================================================================

export function buildMinistryRoleTitle(ministryId: MinistryId, leaderTitle?: string): string {
  switch (ministryId) {
    case 'head_of_government':
      return leaderTitle || 'Capo del Governo';
    case 'economy':
      return 'Ministro dell’Economia e delle Finanze';
    case 'foreign':
      return 'Ministro degli Affari Esteri';
    case 'defense':
      return 'Ministro della Difesa';
    case 'interior':
      return 'Ministro dell’Interno';
    case 'energy':
      return 'Ministro dell’Energia e della Transizione';
    case 'health':
      return 'Ministro della Salute e del Welfare';
    case 'justice':
      return 'Ministro della Giustizia';
    case 'intelligence':
      return 'Direttore Nazionale Intelligence & Cyber';
  }
}

// ============================================================================
// HANDCRAFTED SEED DEFINITIONS (100% FICTIONAL CHARACTERS)
// ============================================================================

interface HandcraftedSeed {
  id: string;
  firstName: string;
  lastName: string;
  age: number;
  gender: 'M' | 'F';
  birthplace: string;
  partyId: string; // Exact party id or 'independent'
  partyFallback?: 'lead_coalition' | 'coalition' | 'lead_opposition' | 'opposition' | 'independent';
  roleTitle: string;
  ministryId: MinistryId | null;
  econAxis?: number;
  socialAxis?: number;
  greenAxis?: number;
  bio: string;
  background: string;
  competence: number;
  loyalty: number;
  charisma: number;
  integrity: number;
  ambition: number;
  traits: PoliticianTraitId[];
  portraitKey?: string;
  uniform?: boolean;
  tenureDays: number;
}

const ITALY_ROSTER_SEEDS: HandcraftedSeed[] = [
  // --- 9 CABINET MINISTERS ---
  {
    id: 'pol_380_premier',
    firstName: 'Chiara',
    lastName: 'Bellini',
    age: 48,
    gender: 'F',
    birthplace: 'Roma',
    partyId: 'it_fdi',
    partyFallback: 'lead_coalition',
    roleTitle: 'Presidente del Consiglio',
    ministryId: 'head_of_government',
    bio: 'Leader della coalizione di centrodestra, guida Palazzo Chigi puntando su sovranità industriale, pragmatismo atlantico e disciplina della maggioranza.',
    background: 'Laureata in Scienze Politiche, già vicepresidente della Camera e leader di partito dal 2019.',
    competence: 83,
    loyalty: 95,
    charisma: 88,
    integrity: 76,
    ambition: 86,
    traits: ['iron_chancellor', 'charismatic_orator'],
    portraitKey: 'it_premier',
    tenureDays: 420,
  },
  {
    id: 'pol_380_economy',
    firstName: 'Lorenzo',
    lastName: 'Conti',
    age: 58,
    gender: 'M',
    birthplace: 'Milano',
    partyId: 'independent',
    partyFallback: 'independent',
    roleTitle: 'Ministro dell’Economia e delle Finanze',
    ministryId: 'economy',
    econAxis: 0.12,
    socialAxis: 0.05,
    greenAxis: 0.04,
    bio: 'Economista indipendente di altissimo profilo, è il garante della tenuta dei conti pubblici italiani davanti a Bruxelles, BCE e mercati sovrani.',
    background: 'PhD in Macroeconomia, ex Direttore Generale del Tesoro e membro del comitato esecutivo di istituzioni finanziarie europee.',
    competence: 90,
    loyalty: 78,
    charisma: 64,
    integrity: 88,
    ambition: 52,
    traits: ['fiscal_hawk', 'pragmatic_industrialist'],
    portraitKey: 'it_economy',
    tenureDays: 420,
  },
  {
    id: 'pol_380_foreign',
    firstName: 'Matteo',
    lastName: 'Rinaldi',
    age: 61,
    gender: 'M',
    birthplace: 'Torino',
    partyId: 'it_fi',
    partyFallback: 'coalition',
    roleTitle: 'Ministro degli Affari Esteri e Vicepremier',
    ministryId: 'foreign',
    bio: 'Volto europeista e moderato dell’esecutivo, tesse accordi strategici nel Mediterraneo, in sede G7 e nelle istituzioni comunitarie.',
    background: 'Già alto funzionario al Parlamento Europeo e ambasciatore di lungo corso nelle capitali G7.',
    competence: 82,
    loyalty: 81,
    charisma: 79,
    integrity: 78,
    ambition: 68,
    traits: ['diplomatic_envoy', 'backroom_broker'],
    portraitKey: 'it_foreign',
    tenureDays: 420,
  },
  {
    id: 'pol_380_defense',
    firstName: 'Marco',
    lastName: 'Valeri',
    age: 56,
    gender: 'M',
    birthplace: 'Bologna',
    partyId: 'it_fdi',
    partyFallback: 'lead_coalition',
    roleTitle: 'Ministro della Difesa',
    ministryId: 'defense',
    bio: 'Promotore dell’ammodernamento delle Forze Armate, della filiera aerospaziale italiana e del pilastro europeo in seno alla NATO.',
    background: 'Ex manager del settore aerospaziale e presidente della Commissione Difesa del Senato.',
    competence: 84,
    loyalty: 87,
    charisma: 72,
    integrity: 81,
    ambition: 66,
    traits: ['defense_architect', 'pragmatic_industrialist'],
    portraitKey: 'it_defense',
    tenureDays: 420,
  },
  {
    id: 'pol_380_interior',
    firstName: 'Davide',
    lastName: 'Ferri',
    age: 54,
    gender: 'M',
    birthplace: 'Bergamo',
    partyId: 'it_lega',
    partyFallback: 'coalition',
    roleTitle: 'Ministro dell’Interno e Vicepremier',
    ministryId: 'interior',
    bio: 'Leader della corrente autonomista e securitaria: molto popolare nei territori produttivi del Nord, ma spesso al centro di scontri mediatici.',
    background: 'Già governatore regionale e segretario federale del partito autonomista.',
    competence: 72,
    loyalty: 69,
    charisma: 81,
    integrity: 54,
    ambition: 88,
    traits: ['populist_tribune', 'controversial_figure'],
    portraitKey: 'it_interior',
    tenureDays: 420,
  },
  {
    id: 'pol_380_energy',
    firstName: 'Alessia',
    lastName: 'Marchetti',
    age: 47,
    gender: 'F',
    birthplace: 'Genova',
    partyId: 'it_fi',
    partyFallback: 'coalition',
    roleTitle: 'Ministro dell’Energia e della Transizione',
    ministryId: 'energy',
    bio: 'Ingegnere energetico fautrice di un mix pragmatico tra rinnovabili, rigassificatori, interconnessioni mediterranee e nucleare SMR.',
    background: 'Laurea al Politecnico di Milano, ex dirigente di reti elettriche ad alta tensione.',
    competence: 86,
    loyalty: 80,
    charisma: 71,
    integrity: 84,
    ambition: 63,
    traits: ['energy_technocrat', 'pragmatic_industrialist'],
    portraitKey: 'it_energy',
    tenureDays: 390,
  },
  {
    id: 'pol_380_health',
    firstName: 'Giulia',
    lastName: 'Ferraro',
    age: 52,
    gender: 'F',
    birthplace: 'Padova',
    partyId: 'independent',
    partyFallback: 'independent',
    roleTitle: 'Ministro della Salute e del Welfare',
    ministryId: 'health',
    econAxis: -0.1,
    socialAxis: -0.05,
    greenAxis: 0.14,
    bio: 'Medico e direttrice sanitaria di fama nazionale, chiamata a ridurre le liste d’attesa e rafforzare la sanità territoriale.',
    background: 'Ordinaria di Sanità Pubblica, già direttrice di un policlinico universitario del Nord-Est.',
    competence: 85,
    loyalty: 77,
    charisma: 70,
    integrity: 89,
    ambition: 48,
    traits: ['welfare_champion'],
    tenureDays: 360,
  },
  {
    id: 'pol_380_justice',
    firstName: 'Edoardo',
    lastName: 'Galli',
    age: 64,
    gender: 'M',
    birthplace: 'Venezia',
    partyId: 'it_fdi',
    partyFallback: 'lead_coalition',
    roleTitle: 'Ministro della Giustizia',
    ministryId: 'justice',
    bio: 'Giurista garantista impegnato nella digitalizzazione dei tribunali civili e nella semplificazione del codice degli appalti.',
    background: 'Ex magistrato di Cassazione e professore emerito di diritto processuale penale.',
    competence: 79,
    loyalty: 82,
    charisma: 66,
    integrity: 82,
    ambition: 55,
    traits: ['reformist_jurist'],
    tenureDays: 420,
  },
  {
    id: 'pol_380_intelligence',
    firstName: 'Roberto',
    lastName: 'Sarti',
    age: 60,
    gender: 'M',
    birthplace: 'La Spezia',
    partyId: 'independent',
    partyFallback: 'independent',
    roleTitle: 'Direttore Nazionale Intelligence & Cyber',
    ministryId: 'intelligence',
    econAxis: 0.04,
    socialAxis: 0.12,
    greenAxis: 0.0,
    bio: 'Ammiraglio della riserva con esperienza nei comandi NATO, guida la protezione delle infrastrutture critiche e il controspionaggio.',
    background: 'Accademia Navale di Livorno, già vice-direttore del comparto cyber-difesa europeo.',
    competence: 88,
    loyalty: 85,
    charisma: 61,
    integrity: 86,
    ambition: 45,
    traits: ['spymaster'],
    portraitKey: 'it_intel',
    uniform: true,
    tenureDays: 420,
  },

  // --- 8 OPPOSITION LEADERS, COALITION RESERVES & INDEPENDENT TECHNOCRATS ---
  {
    id: 'pol_380_opp_pd',
    firstName: 'Elena',
    lastName: 'Santoro',
    age: 43,
    gender: 'F',
    birthplace: 'Firenze',
    partyId: 'it_pd',
    partyFallback: 'lead_opposition',
    roleTitle: 'Leader dell’Opposizione e Segretaria PD',
    ministryId: null,
    bio: 'Principale sfidante del Governo in Parlamento: unisce agenda sociale, difesa della sanità pubblica, salario minimo ed europeismo federale.',
    background: 'Già europarlamentare e assessora regionale al Lavoro e alla Transizione Ecologica.',
    competence: 80,
    loyalty: 74,
    charisma: 86,
    integrity: 83,
    ambition: 89,
    traits: ['charismatic_orator', 'welfare_champion'],
    portraitKey: 'it_opposition',
    tenureDays: 0,
  },
  {
    id: 'pol_380_opp_m5s',
    firstName: 'Filippo',
    lastName: 'Barone',
    age: 53,
    gender: 'M',
    birthplace: 'Bari',
    partyId: 'it_m5s',
    partyFallback: 'opposition',
    roleTitle: 'Presidente del Movimento 5 Stelle',
    ministryId: null,
    bio: 'Giurista prestato alla politica, guida il fronte civico-populista con forte attenzione a legalità, sostegno al reddito e pace diplomatica.',
    background: 'Professore ordinario di Diritto Civile e avvocato cassazionista.',
    competence: 77,
    loyalty: 70,
    charisma: 82,
    integrity: 76,
    ambition: 85,
    traits: ['populist_tribune', 'reformist_jurist'],
    tenureDays: 0,
  },
  {
    id: 'pol_380_res_lega',
    firstName: 'Claudio',
    lastName: 'Pellegrini',
    age: 51,
    gender: 'M',
    birthplace: 'Brescia',
    partyId: 'it_lega',
    partyFallback: 'coalition',
    roleTitle: 'Capogruppo Lega alla Camera',
    ministryId: null,
    bio: 'Mediatore pragmatico dell’ala industriale lombardo-veneta, molto vicino alle PMI manifatturiere e ai distretti export.',
    background: 'Imprenditore meccanico e parlamentare di tre legislature, esperto di infrastrutture.',
    competence: 78,
    loyalty: 76,
    charisma: 68,
    integrity: 71,
    ambition: 74,
    traits: ['backroom_broker', 'pragmatic_industrialist'],
    tenureDays: 0,
  },
  {
    id: 'pol_380_opp_az',
    firstName: 'Sofia',
    lastName: 'Lombardi',
    age: 46,
    gender: 'F',
    birthplace: 'Milano',
    partyId: 'it_az',
    partyFallback: 'opposition',
    roleTitle: 'Leader di Azione / Liberali',
    ministryId: null,
    bio: 'Voce del centro riformista ed europeista, sostiene nucleare pulito, taglio del cuneo fiscale e investimenti in alta tecnologia.',
    background: 'Economista industriale, già consulente strategica per la competitività europea.',
    competence: 85,
    loyalty: 72,
    charisma: 77,
    integrity: 84,
    ambition: 80,
    traits: ['fiscal_hawk', 'energy_technocrat'],
    tenureDays: 0,
  },
  {
    id: 'pol_380_opp_avs',
    firstName: 'Tommaso',
    lastName: 'Greco',
    age: 49,
    gender: 'M',
    birthplace: 'Bologna',
    partyId: 'it_avs',
    partyFallback: 'opposition',
    roleTitle: 'Portavoce Alleanza Verdi e Sinistra',
    ministryId: null,
    bio: 'Volto della transizione ecologica radicale, batte su rinnovabili al 100%, giustizia climatica e fiscalità progressiva.',
    background: 'Climatologo e attivista ambientale eletto in Parlamento nel collegio emiliano.',
    competence: 76,
    loyalty: 75,
    charisma: 78,
    integrity: 85,
    ambition: 72,
    traits: ['green_visionary', 'welfare_champion'],
    tenureDays: 0,
  },
  {
    id: 'pol_380_res_fdi',
    firstName: 'Beatrice',
    lastName: 'Cattaneo',
    age: 55,
    gender: 'F',
    birthplace: 'Roma',
    partyId: 'it_fdi',
    partyFallback: 'lead_coalition',
    roleTitle: 'Presidente Commissione Esteri (FdI)',
    ministryId: null,
    bio: 'Fedelissima della Premier, coordina i rapporti transatlantici e i dossier del Piano Mediterraneo per energia e cooperazione.',
    background: 'Analista geopolitica e senatrice, già relatrice della legge di bilancio.',
    competence: 81,
    loyalty: 89,
    charisma: 74,
    integrity: 79,
    ambition: 75,
    traits: ['diplomatic_envoy', 'iron_chancellor'],
    tenureDays: 0,
  },
  {
    id: 'pol_380_res_pd',
    firstName: 'Riccardo',
    lastName: 'Fontana',
    age: 44,
    gender: 'M',
    birthplace: 'Napoli',
    partyId: 'it_pd',
    partyFallback: 'lead_opposition',
    roleTitle: 'Responsabile Economia & Lavoro PD',
    ministryId: null,
    bio: 'Economista del lavoro specializzato in Mezzogiorno, politiche industriali verdi e rafforzamento della contrattazione collettiva.',
    background: 'Docente universitario di Politica Economica e consigliere economico parlamentare.',
    competence: 82,
    loyalty: 78,
    charisma: 73,
    integrity: 84,
    ambition: 71,
    traits: ['welfare_champion', 'green_visionary'],
    tenureDays: 0,
  },
  {
    id: 'pol_380_tech_energy',
    firstName: 'Valeria',
    lastName: 'Brambilla',
    age: 50,
    gender: 'F',
    birthplace: 'Trieste',
    partyId: 'independent',
    partyFallback: 'independent',
    roleTitle: 'Commissaria Tecnica Reti & Nucleare SMR',
    ministryId: null,
    econAxis: 0.08,
    socialAxis: -0.08,
    greenAxis: 0.18,
    bio: 'Esperta di ingegneria nucleare di quarta generazione e accumulo idroelettrico, stimata trasversalmente da maggioranza e opposizione.',
    background: 'Ricercatrice internazionale presso consorzi energetici europei e consigliere tecnico indipendente.',
    competence: 91,
    loyalty: 76,
    charisma: 66,
    integrity: 91,
    ambition: 46,
    traits: ['energy_technocrat', 'green_visionary'],
    tenureDays: 0,
  },
];

// Top Global Powers handcrafted key figures (PM + Economy, Foreign, Defense, Intelligence + key opposition)
const GLOBAL_POWER_SEEDS: Record<string, HandcraftedSeed[]> = {
  // STATI UNITI
  '840': [
    {
      id: 'pol_840_premier',
      firstName: 'Arthur',
      lastName: 'Vance',
      age: 62,
      gender: 'M',
      birthplace: 'Columbus',
      partyId: 'us_gop',
      partyFallback: 'lead_coalition',
      roleTitle: 'Presidente degli Stati Uniti',
      ministryId: 'head_of_government',
      bio: 'Guida la Casa Bianca con una dottrina di reshoring industriale, supremazia energetica e competizione tecnologica strategica.',
      background: 'Già governatore del Midwest e senatore federale con un passato nell’industria manifatturiera.',
      competence: 82,
      loyalty: 95,
      charisma: 86,
      integrity: 70,
      ambition: 91,
      traits: ['iron_chancellor', 'pragmatic_industrialist'],
      portraitKey: 'us_president',
      tenureDays: 365,
    },
    {
      id: 'pol_840_economy',
      firstName: 'Margaret',
      lastName: 'Thornton',
      age: 57,
      gender: 'F',
      birthplace: 'Chicago',
      partyId: 'us_gop',
      partyFallback: 'lead_coalition',
      roleTitle: 'Segretario al Tesoro',
      ministryId: 'economy',
      bio: 'Banchiera e macroeconomista incaricata di bilanciare dazi selettivi, crescita del PIL e stabilità del dollaro.',
      background: 'Ex vice-governatrice di Federal Reserve regionale e direttrice di ricerca finanziaria.',
      competence: 88,
      loyalty: 82,
      charisma: 71,
      integrity: 84,
      ambition: 64,
      traits: ['fiscal_hawk', 'pragmatic_industrialist'],
      tenureDays: 365,
    },
    {
      id: 'pol_840_foreign',
      firstName: 'Nathaniel',
      lastName: 'Brooks',
      age: 59,
      gender: 'M',
      birthplace: 'Boston',
      partyId: 'us_gop',
      partyFallback: 'lead_coalition',
      roleTitle: 'Segretario di Stato',
      ministryId: 'foreign',
      bio: 'Diplomatico realista focalizzato su Indo-Pacifico, alleanze NATO e sicurezza delle rotte marittime globali.',
      background: 'Già presidente della Commissione Esteri del Senato e ambasciatore presso le Nazioni Unite.',
      competence: 84,
      loyalty: 84,
      charisma: 78,
      integrity: 77,
      ambition: 76,
      traits: ['diplomatic_envoy'],
      tenureDays: 365,
    },
    {
      id: 'pol_840_defense',
      firstName: 'Raymond',
      lastName: 'Holloway',
      age: 63,
      gender: 'M',
      birthplace: 'San Antonio',
      partyId: 'independent',
      partyFallback: 'independent',
      roleTitle: 'Segretario della Difesa',
      ministryId: 'defense',
      econAxis: 0.15,
      socialAxis: 0.25,
      greenAxis: -0.1,
      bio: 'Generale a quattro stelle in congedo, guida la modernizzazione aerospaziale, cyber e navale del Pentagono.',
      background: 'Trentacinque anni nelle Forze Armate USA, già comandante congiunto nel Pacifico.',
      competence: 89,
      loyalty: 86,
      charisma: 73,
      integrity: 85,
      ambition: 55,
      traits: ['defense_architect'],
      uniform: true,
      tenureDays: 365,
    },
    {
      id: 'pol_840_intelligence',
      firstName: 'Claire',
      lastName: 'Donovan',
      age: 52,
      gender: 'F',
      birthplace: 'Arlington',
      partyId: 'independent',
      partyFallback: 'independent',
      roleTitle: 'Direttrice National Intelligence',
      ministryId: 'intelligence',
      econAxis: 0.0,
      socialAxis: 0.1,
      greenAxis: 0.0,
      bio: 'Analista di lungo corso a capo del coordinamento tra le agenzie di intelligence e sicurezza informatica statunitensi.',
      background: 'Ex vicedirettrice operazioni cyber e sicurezza nazionale.',
      competence: 87,
      loyalty: 83,
      charisma: 64,
      integrity: 84,
      ambition: 50,
      traits: ['spymaster'],
      tenureDays: 365,
    },
    {
      id: 'pol_840_opp_dem',
      firstName: 'Victoria',
      lastName: 'Ramirez',
      age: 49,
      gender: 'F',
      birthplace: 'Denver',
      partyId: 'us_dem',
      partyFallback: 'lead_opposition',
      roleTitle: 'Leader Democratica al Congresso',
      ministryId: null,
      bio: 'Guida l’opposizione democratica con un programma su sanità accessibile, semiconduttori e transizione pulita.',
      background: 'Già governatrice del Colorado e procuratrice generale statale.',
      competence: 83,
      loyalty: 75,
      charisma: 84,
      integrity: 81,
      ambition: 88,
      traits: ['charismatic_orator', 'green_visionary'],
      tenureDays: 0,
    },
  ],

  // GERMANIA
  '276': [
    {
      id: 'pol_276_premier',
      firstName: 'Friedrich',
      lastName: 'Weber',
      age: 64,
      gender: 'M',
      birthplace: 'Colonia',
      partyId: 'de_cdu',
      partyFallback: 'lead_coalition',
      roleTitle: 'Cancelliere Federale',
      ministryId: 'head_of_government',
      bio: 'Cancelliere della grande coalizione, impegnato nel rilancio industriale tedesco, nella difesa europea e nella stabilità fiscale.',
      background: 'Giurista d’impresa e leader cristiano-democratico con lunga esperienza parlamentare al Bundestag.',
      competence: 85,
      loyalty: 94,
      charisma: 77,
      integrity: 83,
      ambition: 82,
      traits: ['iron_chancellor', 'fiscal_hawk'],
      portraitKey: 'de_chancellor',
      tenureDays: 300,
    },
    {
      id: 'pol_276_economy',
      firstName: 'Katrin',
      lastName: 'Hoffmann',
      age: 53,
      gender: 'F',
      birthplace: 'Amburgo',
      partyId: 'de_spd',
      partyFallback: 'coalition',
      roleTitle: 'Ministro Federale delle Finanze',
      ministryId: 'economy',
      bio: 'Economista socialdemocratica che bilancia il freno al debito con investimenti pubblici su reti, chip e transizione industriale.',
      background: 'Ex senatrice alle Finanze di Amburgo e ricercatrice in economia pubblica.',
      competence: 86,
      loyalty: 79,
      charisma: 72,
      integrity: 86,
      ambition: 70,
      traits: ['pragmatic_industrialist', 'fiscal_hawk'],
      tenureDays: 300,
    },
    {
      id: 'pol_276_foreign',
      firstName: 'Stefan',
      lastName: 'Brandt',
      age: 58,
      gender: 'M',
      birthplace: 'Monaco di Baviera',
      partyId: 'de_cdu',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro Federale degli Esteri',
      ministryId: 'foreign',
      bio: 'Sostiene il rafforzamento dell’asse franco-tedesco-italiano e una politica estera europea più autonoma e assertiva.',
      background: 'Diplomatico di carriera e già consigliere per la sicurezza alla Cancelleria.',
      competence: 84,
      loyalty: 85,
      charisma: 76,
      integrity: 84,
      ambition: 67,
      traits: ['diplomatic_envoy'],
      tenureDays: 300,
    },
    {
      id: 'pol_276_defense',
      firstName: 'Lukas',
      lastName: 'Hartmann',
      age: 55,
      gender: 'M',
      birthplace: 'Hannover',
      partyId: 'de_spd',
      partyFallback: 'coalition',
      roleTitle: 'Ministro Federale della Difesa',
      ministryId: 'defense',
      bio: 'Artefice della riorganizzazione della Bundeswehr e dei programmi europei di difesa aerea e munizionamento.',
      background: 'Già ministro dell’Interno regionale e ufficiale della riserva.',
      competence: 86,
      loyalty: 82,
      charisma: 79,
      integrity: 85,
      ambition: 78,
      traits: ['defense_architect', 'charismatic_orator'],
      tenureDays: 300,
    },
    {
      id: 'pol_276_intelligence',
      firstName: 'Sabine',
      lastName: 'Richter',
      age: 56,
      gender: 'F',
      birthplace: 'Francoforte',
      partyId: 'independent',
      partyFallback: 'independent',
      roleTitle: 'Direttrice BND & Sicurezza Cyber',
      ministryId: 'intelligence',
      econAxis: 0.02,
      socialAxis: 0.06,
      greenAxis: 0.05,
      bio: 'Specialista in controspionaggio industriale e difesa delle infrastrutture energetiche ed informatiche europee.',
      background: 'Giurista amministrativa, vent’anni nei servizi di sicurezza federali.',
      competence: 87,
      loyalty: 84,
      charisma: 60,
      integrity: 88,
      ambition: 45,
      traits: ['spymaster'],
      tenureDays: 300,
    },
    {
      id: 'pol_276_opp_gruene',
      firstName: 'Hanna',
      lastName: 'Lindner',
      age: 44,
      gender: 'F',
      birthplace: 'Friburgo',
      partyId: 'de_gruene',
      partyFallback: 'opposition',
      roleTitle: 'Copresidente Bündnis 90 / Die Grünen',
      ministryId: null,
      bio: 'Promuove una rapida elettrificazione industriale, eolico del Mare del Nord e integrazione fiscale europea.',
      background: 'Ingegnere ambientale e deputata federale.',
      competence: 81,
      loyalty: 74,
      charisma: 80,
      integrity: 85,
      ambition: 79,
      traits: ['green_visionary', 'charismatic_orator'],
      tenureDays: 0,
    },
  ],

  // FRANCIA
  '250': [
    {
      id: 'pol_250_premier',
      firstName: 'Julien',
      lastName: 'Moreau',
      age: 49,
      gender: 'M',
      birthplace: 'Lione',
      partyId: 'fr_ren',
      partyFallback: 'lead_coalition',
      roleTitle: 'Presidente della Repubblica',
      ministryId: 'head_of_government',
      bio: 'Guida l’Eliseo puntando su autonomia strategica europea, flotta nucleare civile, intelligenza artificiale e riforma del lavoro.',
      background: 'Ex alto funzionario del Tesoro francese e ministro dell’Industria e Innovazione.',
      competence: 84,
      loyalty: 95,
      charisma: 85,
      integrity: 76,
      ambition: 90,
      traits: ['charismatic_orator', 'diplomatic_envoy'],
      portraitKey: 'fr_president',
      tenureDays: 720,
    },
    {
      id: 'pol_250_economy',
      firstName: 'Claire',
      lastName: 'Laurent',
      age: 51,
      gender: 'F',
      birthplace: 'Parigi',
      partyId: 'fr_ren',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro dell’Economia e delle Finanze',
      ministryId: 'economy',
      bio: 'Gestisce la riduzione graduale del deficit francese proteggendo gli investimenti in nucleare, aerospazio e startup AI.',
      background: 'Ispettrice delle Finanze, già dirigente presso la Banca Europea per gli Investimenti.',
      competence: 87,
      loyalty: 84,
      charisma: 73,
      integrity: 85,
      ambition: 72,
      traits: ['fiscal_hawk', 'pragmatic_industrialist'],
      tenureDays: 450,
    },
    {
      id: 'pol_250_foreign',
      firstName: 'Antoine',
      lastName: 'Lefevre',
      age: 57,
      gender: 'M',
      birthplace: 'Strasburgo',
      partyId: 'fr_lr',
      partyFallback: 'coalition',
      roleTitle: 'Ministro dell’Europa e degli Esteri',
      ministryId: 'foreign',
      bio: 'Architetto della diplomazia francese nel Consiglio di Sicurezza ONU, nel Sahel e nei vertici dell’Unione Europea.',
      background: 'Diplomatico di rango, già ambasciatore a Berlino e presso l’Unione Europea.',
      competence: 85,
      loyalty: 79,
      charisma: 78,
      integrity: 82,
      ambition: 71,
      traits: ['diplomatic_envoy'],
      tenureDays: 420,
    },
    {
      id: 'pol_250_defense',
      firstName: 'Henri',
      lastName: 'Delacroix',
      age: 60,
      gender: 'M',
      birthplace: 'Tolone',
      partyId: 'fr_ren',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro delle Forze Armate',
      ministryId: 'defense',
      bio: 'Responsabile della deterrenza strategica, dell’industria navale-aeronautica e delle operazioni di difesa europea.',
      background: 'Ex ammiraglio e consigliere militare dell’Eliseo.',
      competence: 88,
      loyalty: 86,
      charisma: 74,
      integrity: 84,
      ambition: 61,
      traits: ['defense_architect'],
      uniform: true,
      tenureDays: 510,
    },
    {
      id: 'pol_250_intelligence',
      firstName: 'Isabelle',
      lastName: 'Garnier',
      age: 54,
      gender: 'F',
      birthplace: 'Bordeaux',
      partyId: 'independent',
      partyFallback: 'independent',
      roleTitle: 'Direttrice DGSE & Cyberdifesa',
      ministryId: 'intelligence',
      econAxis: 0.05,
      socialAxis: 0.12,
      greenAxis: 0.0,
      bio: 'Coordina l’intelligence estera francese e la protezione tecnologica dei campioni industriali strategici.',
      background: 'Ex prefetto e responsabile della sicurezza nazionale al Segretariato della Difesa.',
      competence: 86,
      loyalty: 85,
      charisma: 62,
      integrity: 85,
      ambition: 48,
      traits: ['spymaster'],
      tenureDays: 480,
    },
    {
      id: 'pol_250_opp_rn',
      firstName: 'Camille',
      lastName: 'Chevalier',
      age: 46,
      gender: 'F',
      birthplace: 'Lilla',
      partyId: 'fr_rn',
      partyFallback: 'opposition',
      roleTitle: 'Leader Rassemblement National',
      ministryId: null,
      bio: 'Prima sfidante populista-nazionale, contesta le politiche fiscali e migratorie chiedendo protezionismo industriale.',
      background: 'Già eurodeputata e presidente di gruppo all’Assemblea Nazionale.',
      competence: 75,
      loyalty: 70,
      charisma: 85,
      integrity: 64,
      ambition: 92,
      traits: ['populist_tribune', 'charismatic_orator'],
      tenureDays: 0,
    },
  ],

  // REGNO UNITO
  '826': [
    {
      id: 'pol_826_premier',
      firstName: 'Graham',
      lastName: 'Mercer',
      age: 57,
      gender: 'M',
      birthplace: 'Manchester',
      partyId: 'uk_lab',
      partyFallback: 'lead_coalition',
      roleTitle: 'Primo Ministro',
      ministryId: 'head_of_government',
      bio: 'Guida Downing Street con una piattaforma di crescita disciplinata, rinnovo del NHS, eolico offshore e riavvicinamento pragmatico all’UE.',
      background: 'Già Procuratore Generale e deputato laburista di lunga esperienza istituzionale.',
      competence: 83,
      loyalty: 94,
      charisma: 76,
      integrity: 84,
      ambition: 83,
      traits: ['reformist_jurist', 'iron_chancellor'],
      portraitKey: 'uk_pm',
      tenureDays: 540,
    },
    {
      id: 'pol_826_economy',
      firstName: 'Eleanor',
      lastName: 'Whitmore',
      age: 49,
      gender: 'F',
      birthplace: 'Leeds',
      partyId: 'uk_lab',
      partyFallback: 'lead_coalition',
      roleTitle: 'Cancelliere dello Scacchiere',
      ministryId: 'economy',
      bio: 'Economista formatasi alla Bank of England, impone regole fiscali credibili per finanziare infrastrutture e sanità.',
      background: 'Ex analista macroeconomica della Bank of England e parlamentare laburista.',
      competence: 86,
      loyalty: 85,
      charisma: 72,
      integrity: 85,
      ambition: 74,
      traits: ['fiscal_hawk', 'pragmatic_industrialist'],
      tenureDays: 540,
    },
    {
      id: 'pol_826_foreign',
      firstName: 'Alistair',
      lastName: 'Finch',
      age: 54,
      gender: 'M',
      birthplace: 'Londra',
      partyId: 'uk_lab',
      partyFallback: 'lead_coalition',
      roleTitle: 'Segretario agli Affari Esteri',
      ministryId: 'foreign',
      bio: 'Promuove un nuovo patto di sicurezza con l’Unione Europea preservando la relazione speciale con Washington e il Commonwealth.',
      background: 'Giurista internazionale ed ex sottosegretario al commercio.',
      competence: 82,
      loyalty: 83,
      charisma: 79,
      integrity: 80,
      ambition: 72,
      traits: ['diplomatic_envoy'],
      tenureDays: 540,
    },
    {
      id: 'pol_826_defense',
      firstName: 'Duncan',
      lastName: 'Gallagher',
      age: 59,
      gender: 'M',
      birthplace: 'Edimburgo',
      partyId: 'uk_lab',
      partyFallback: 'lead_coalition',
      roleTitle: 'Segretario alla Difesa',
      ministryId: 'defense',
      bio: 'Coordina la Royal Navy, il programma AUKUS e il sostegno militare britannico sul fianco orientale NATO.',
      background: 'Ex presidente del comitato parlamentare per la sicurezza nazionale.',
      competence: 85,
      loyalty: 84,
      charisma: 71,
      integrity: 83,
      ambition: 64,
      traits: ['defense_architect'],
      tenureDays: 540,
    },
    {
      id: 'pol_826_intelligence',
      firstName: 'Fiona',
      lastName: 'Caldwell',
      age: 55,
      gender: 'F',
      birthplace: 'Bristol',
      partyId: 'independent',
      partyFallback: 'independent',
      roleTitle: 'Direttrice Joint Intelligence & GCHQ',
      ministryId: 'intelligence',
      econAxis: 0.0,
      socialAxis: 0.05,
      greenAxis: 0.05,
      bio: 'Figura tecnica di riferimento nella rete Five Eyes, esperta in guerra informatica e sicurezza delle infrastrutture.',
      background: 'Trent’anni nell’intelligence britannica e nella sicurezza delle telecomunicazioni.',
      competence: 89,
      loyalty: 86,
      charisma: 61,
      integrity: 89,
      ambition: 44,
      traits: ['spymaster'],
      tenureDays: 540,
    },
    {
      id: 'pol_826_opp_con',
      firstName: 'Oliver',
      lastName: 'Ashworth',
      age: 51,
      gender: 'M',
      birthplace: 'Oxford',
      partyId: 'uk_con',
      partyFallback: 'lead_opposition',
      roleTitle: 'Leader dell’Opposizione (Conservative)',
      ministryId: null,
      bio: 'Guida i Conservatori chiedendo tagli fiscali per la City, deregolamentazione e controllo rigoroso della spesa pubblica.',
      background: 'Ex ministro del Commercio ed economista di mercato.',
      competence: 80,
      loyalty: 74,
      charisma: 78,
      integrity: 76,
      ambition: 87,
      traits: ['fiscal_hawk', 'backroom_broker'],
      tenureDays: 0,
    },
  ],

  // RUSSIA
  '643': [
    {
      id: 'pol_643_premier',
      firstName: 'Viktor',
      lastName: 'Volkov',
      age: 66,
      gender: 'M',
      birthplace: 'San Pietroburgo',
      partyId: 'ru_er',
      partyFallback: 'lead_coalition',
      roleTitle: 'Presidente della Federazione',
      ministryId: 'head_of_government',
      bio: 'Domina l’apparato statale e di sicurezza di Mosca, guidando la riconversione dell’economia verso Asia, difesa ed export energetico.',
      background: 'Veterano degli apparati di sicurezza e alto dirigente statale dagli anni ’90.',
      competence: 80,
      loyalty: 98,
      charisma: 78,
      integrity: 48,
      ambition: 95,
      traits: ['iron_chancellor', 'spymaster'],
      portraitKey: 'ru_president',
      tenureDays: 1460,
    },
    {
      id: 'pol_643_economy',
      firstName: 'Alexei',
      lastName: 'Morozov',
      age: 56,
      gender: 'M',
      birthplace: 'Mosca',
      partyId: 'independent',
      partyFallback: 'independent',
      roleTitle: 'Ministro delle Finanze e Sviluppo',
      ministryId: 'economy',
      econAxis: 0.15,
      socialAxis: 0.35,
      greenAxis: -0.3,
      bio: 'Tecnocrate macroeconomico impegnato a contenere l’inflazione di guerra e gestire i canali commerciali alternativi.',
      background: 'Ex banchiere centrale e direttore del dipartimento fiscale federale.',
      competence: 86,
      loyalty: 82,
      charisma: 60,
      integrity: 74,
      ambition: 54,
      traits: ['fiscal_hawk'],
      tenureDays: 900,
    },
    {
      id: 'pol_643_foreign',
      firstName: 'Sergei',
      lastName: 'Orlov',
      age: 67,
      gender: 'M',
      birthplace: 'Mosca',
      partyId: 'ru_er',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro degli Affari Esteri',
      ministryId: 'foreign',
      bio: 'Diplomatico di lungo corso focalizzato sul consolidamento del blocco BRICS+, sull’asse con Pechino e sul Sud globale.',
      background: 'Quarant’anni nella diplomazia russa e alle Nazioni Unite.',
      competence: 82,
      loyalty: 89,
      charisma: 72,
      integrity: 62,
      ambition: 58,
      traits: ['diplomatic_envoy'],
      tenureDays: 1200,
    },
    {
      id: 'pol_643_defense',
      firstName: 'Dmitry',
      lastName: 'Sokolov',
      age: 61,
      gender: 'M',
      birthplace: 'Ekaterinburg',
      partyId: 'ru_er',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro della Difesa',
      ministryId: 'defense',
      bio: 'Sovrintende all’industria bellica, alla produzione di droni e artiglieria e al comando strategico federale.',
      background: 'Ingegnere aerospaziale e già responsabile del complesso militare-industriale.',
      competence: 79,
      loyalty: 88,
      charisma: 65,
      integrity: 52,
      ambition: 72,
      traits: ['defense_architect', 'pragmatic_industrialist'],
      uniform: true,
      tenureDays: 600,
    },
    {
      id: 'pol_643_intelligence',
      firstName: 'Nikolai',
      lastName: 'Lebedev',
      age: 63,
      gender: 'M',
      birthplace: 'Novosibirsk',
      partyId: 'ru_er',
      partyFallback: 'lead_coalition',
      roleTitle: 'Direttore Sicurezza & Intelligence Federale',
      ministryId: 'intelligence',
      bio: 'Controlla il controspionaggio interno, la stabilità delle regioni e le operazioni informative estere.',
      background: 'Generale dei servizi di sicurezza interni.',
      competence: 84,
      loyalty: 91,
      charisma: 55,
      integrity: 49,
      ambition: 70,
      traits: ['spymaster', 'controversial_figure'],
      uniform: true,
      tenureDays: 1100,
    },
  ],

  // CINA
  '156': [
    {
      id: 'pol_156_premier',
      firstName: 'Chen',
      lastName: 'Wei',
      age: 65,
      gender: 'M',
      birthplace: 'Hangzhou',
      partyId: 'cn_pcc_core',
      partyFallback: 'lead_coalition',
      roleTitle: 'Presidente della RPC',
      ministryId: 'head_of_government',
      bio: 'Guida il comitato centrale puntando su autosufficienza nei semiconduttori, dominio industriale green e stabilità politica.',
      background: 'Ex segretario di partito delle province costiere industriali e membro del Comitato Permanente.',
      competence: 87,
      loyalty: 98,
      charisma: 79,
      integrity: 74,
      ambition: 94,
      traits: ['iron_chancellor', 'pragmatic_industrialist'],
      portraitKey: 'cn_president',
      tenureDays: 1460,
    },
    {
      id: 'pol_156_economy',
      firstName: 'Lin',
      lastName: 'Hao',
      age: 58,
      gender: 'M',
      birthplace: 'Shanghai',
      partyId: 'cn_pcc_tech',
      partyFallback: 'coalition',
      roleTitle: 'Vicepremier & Ministro Finanze',
      ministryId: 'economy',
      bio: 'Tecnocrate industriale incaricato di stimolare i consumi interni, gestire il debito locale e guidare i piani AI e chip.',
      background: 'Economista di Shanghai ed ex presidente della Commissione Nazionale per lo Sviluppo.',
      competence: 90,
      loyalty: 88,
      charisma: 67,
      integrity: 82,
      ambition: 72,
      traits: ['pragmatic_industrialist', 'fiscal_hawk'],
      tenureDays: 920,
    },
    {
      id: 'pol_156_foreign',
      firstName: 'Zhou',
      lastName: 'Ming',
      age: 62,
      gender: 'M',
      birthplace: 'Pechino',
      partyId: 'cn_pcc_core',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro degli Affari Esteri',
      ministryId: 'foreign',
      bio: 'Architetto delle reti commerciali in Asia, Medio Oriente e America Latina e della diplomazia economica globale.',
      background: 'Ex ambasciatore in Europa e direttore dell’ufficio affari esteri del Comitato Centrale.',
      competence: 86,
      loyalty: 90,
      charisma: 76,
      integrity: 79,
      ambition: 64,
      traits: ['diplomatic_envoy'],
      tenureDays: 840,
    },
    {
      id: 'pol_156_defense',
      firstName: 'Wu',
      lastName: 'Jian',
      age: 61,
      gender: 'M',
      birthplace: 'Nanchino',
      partyId: 'cn_pcc_core',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro della Difesa Nazionale',
      ministryId: 'defense',
      bio: 'Sovrintende all’espansione navale, alla difesa missilistica e alla modernizzazione tecnologica dell’Esercito Popolare.',
      background: 'Ammiraglio di flotta ed ex comandante del teatro orientale.',
      competence: 86,
      loyalty: 92,
      charisma: 66,
      integrity: 76,
      ambition: 62,
      traits: ['defense_architect'],
      uniform: true,
      tenureDays: 700,
    },
    {
      id: 'pol_156_intelligence',
      firstName: 'Mei-Ling',
      lastName: 'Xu',
      age: 54,
      gender: 'F',
      birthplace: 'Shenzhen',
      partyId: 'cn_pcc_core',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro della Sicurezza di Stato',
      ministryId: 'intelligence',
      bio: 'Specialista di sicurezza cibernetica e protezione della proprietà intellettuale strategica.',
      background: 'Ingegnere informatico e dirigente di lungo corso nella cybersicurezza statale.',
      competence: 88,
      loyalty: 91,
      charisma: 61,
      integrity: 78,
      ambition: 63,
      traits: ['spymaster'],
      tenureDays: 640,
    },
  ],

  // UCRAINA
  '804': [
    {
      id: 'pol_804_premier',
      firstName: 'Oleksandr',
      lastName: 'Kovalenko',
      age: 46,
      gender: 'M',
      birthplace: 'Dnipro',
      partyId: 'ua_sn',
      partyFallback: 'lead_coalition',
      roleTitle: 'Presidente dell’Ucraina',
      ministryId: 'head_of_government',
      bio: 'Guida la resistenza nazionale, la diplomazia con UE e NATO e la difesa della rete energetica ucraina sotto attacco.',
      background: 'Già leader riformista e coordinatore della difesa civile nazionale.',
      competence: 83,
      loyalty: 95,
      charisma: 90,
      integrity: 80,
      ambition: 84,
      traits: ['charismatic_orator', 'iron_chancellor'],
      tenureDays: 1050,
    },
    {
      id: 'pol_804_economy',
      firstName: 'Iryna',
      lastName: 'Savchenko',
      age: 44,
      gender: 'F',
      birthplace: 'Kyiv',
      partyId: 'ua_sn',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro dell’Economia e Ricostruzione',
      ministryId: 'economy',
      bio: 'Coordina gli aiuti macrofinanziari europei, la digitalizzazione fiscale e la ricostruzione delle infrastrutture.',
      background: 'Economista formatasi a Kyiv e Londra, esperta in finanza pubblica di emergenza.',
      competence: 85,
      loyalty: 86,
      charisma: 75,
      integrity: 86,
      ambition: 68,
      traits: ['pragmatic_industrialist', 'reformist_jurist'],
      tenureDays: 620,
    },
    {
      id: 'pol_804_foreign',
      firstName: 'Bohdan',
      lastName: 'Melnyk',
      age: 48,
      gender: 'M',
      birthplace: 'Leopoli',
      partyId: 'ua_hol',
      partyFallback: 'coalition',
      roleTitle: 'Ministro degli Affari Esteri',
      ministryId: 'foreign',
      bio: 'Spinge l’adesione all’Unione Europea e gli accordi bilaterali di sicurezza con le capitali occidentali.',
      background: 'Diplomatico di carriera con esperienza a Bruxelles e Varsavia.',
      competence: 84,
      loyalty: 85,
      charisma: 82,
      integrity: 83,
      ambition: 70,
      traits: ['diplomatic_envoy'],
      tenureDays: 580,
    },
    {
      id: 'pol_804_defense',
      firstName: 'Taras',
      lastName: 'Bondarenko',
      age: 51,
      gender: 'M',
      birthplace: 'Kharkiv',
      partyId: 'independent',
      partyFallback: 'independent',
      roleTitle: 'Ministro della Difesa',
      ministryId: 'defense',
      econAxis: 0.1,
      socialAxis: 0.1,
      greenAxis: 0.0,
      bio: 'Supervisiona la filiera nazionale dei droni, la difesa aerea integrata e la logistica del fronte orientale.',
      background: 'Generale dell’esercito ed esperto di guerra elettronica e sistemi autonomi.',
      competence: 88,
      loyalty: 90,
      charisma: 76,
      integrity: 84,
      ambition: 60,
      traits: ['defense_architect'],
      uniform: true,
      tenureDays: 510,
    },
    {
      id: 'pol_804_intelligence',
      firstName: 'Maksym',
      lastName: 'Shevchuk',
      age: 42,
      gender: 'M',
      birthplace: 'Odessa',
      partyId: 'independent',
      partyFallback: 'independent',
      roleTitle: 'Capo dell’Intelligence Militare',
      ministryId: 'intelligence',
      econAxis: 0.05,
      socialAxis: 0.15,
      greenAxis: 0.0,
      bio: 'Coordina la ricognizione strategica, la cyberdifesa delle centrali elettriche e le operazioni asimmetriche.',
      background: 'Ufficiale d’intelligence formato nelle accademie militari alleate.',
      competence: 89,
      loyalty: 91,
      charisma: 70,
      integrity: 83,
      ambition: 66,
      traits: ['spymaster'],
      uniform: true,
      tenureDays: 720,
    },
  ],

  // GIAPPONE
  '392': [
    {
      id: 'pol_392_premier',
      firstName: 'Kenji',
      lastName: 'Takahashi',
      age: 61,
      gender: 'M',
      birthplace: 'Osaka',
      partyId: 'jp_ldp',
      partyFallback: 'lead_coalition',
      roleTitle: 'Primo Ministro',
      ministryId: 'head_of_government',
      bio: 'Guida Tokyo nel rilancio dei salari reali, nel riavvio nucleare sicuro e nel rafforzamento della deterrenza Indo-Pacifica.',
      background: 'Ex ministro del Commercio e dell’Industria (METI) e leader parlamentare LDP.',
      competence: 84,
      loyalty: 93,
      charisma: 74,
      integrity: 82,
      ambition: 79,
      traits: ['pragmatic_industrialist', 'iron_chancellor'],
      tenureDays: 420,
    },
    {
      id: 'pol_392_economy',
      firstName: 'Haruka',
      lastName: 'Watanabe',
      age: 54,
      gender: 'F',
      birthplace: 'Tokyo',
      partyId: 'jp_ldp',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro delle Finanze',
      ministryId: 'economy',
      bio: 'Gestisce la normalizzazione dei tassi, la stabilità dello yen e gli investimenti in semiconduttori e robotica.',
      background: 'Ex alta dirigente della Banca del Giappone e senatrice.',
      competence: 88,
      loyalty: 85,
      charisma: 69,
      integrity: 87,
      ambition: 64,
      traits: ['fiscal_hawk'],
      tenureDays: 420,
    },
    {
      id: 'pol_392_foreign',
      firstName: 'Hiroshi',
      lastName: 'Nakamura',
      age: 59,
      gender: 'M',
      birthplace: 'Kyoto',
      partyId: 'jp_ldp',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro degli Affari Esteri',
      ministryId: 'foreign',
      bio: 'Rafforza i legami G7, il dialogo con Seul e i corridoi energetici con Australia e Sud-Est asiatico.',
      background: 'Ex ambasciatore giapponese negli Stati Uniti e nel Regno Unito.',
      competence: 85,
      loyalty: 84,
      charisma: 75,
      integrity: 86,
      ambition: 62,
      traits: ['diplomatic_envoy'],
      tenureDays: 420,
    },
    {
      id: 'pol_392_defense',
      firstName: 'Daiki',
      lastName: 'Kobayashi',
      age: 57,
      gender: 'M',
      birthplace: 'Fukuoka',
      partyId: 'jp_ldp',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro della Difesa',
      ministryId: 'defense',
      bio: 'Guida l’espansione della difesa missilistica marittima e i programmi congiunti aerospaziali con Italia e Regno Unito.',
      background: 'Esperto di sicurezza marittima e già sottosegretario alla Difesa.',
      competence: 84,
      loyalty: 86,
      charisma: 68,
      integrity: 84,
      ambition: 65,
      traits: ['defense_architect'],
      tenureDays: 420,
    },
    {
      id: 'pol_392_intelligence',
      firstName: 'Shinji',
      lastName: 'Yoshida',
      age: 60,
      gender: 'M',
      birthplace: 'Nagoya',
      partyId: 'independent',
      partyFallback: 'independent',
      roleTitle: 'Direttore Sicurezza Nazionale & Cyber',
      ministryId: 'intelligence',
      econAxis: 0.05,
      socialAxis: 0.15,
      greenAxis: 0.0,
      bio: 'Coordina la protezione delle filiere high-tech giapponesi e l’intelligence marittima nello Stretto.',
      background: 'Veterano dell’Agenzia di Sicurezza Nazionale di Tokyo.',
      competence: 86,
      loyalty: 87,
      charisma: 58,
      integrity: 88,
      ambition: 42,
      traits: ['spymaster'],
      tenureDays: 420,
    },
  ],

  // INDIA
  '356': [
    {
      id: 'pol_356_premier',
      firstName: 'Rajesh',
      lastName: 'Deshmukh',
      age: 63,
      gender: 'M',
      birthplace: 'Pune',
      partyId: 'in_bjp',
      partyFallback: 'lead_coalition',
      roleTitle: 'Primo Ministro',
      ministryId: 'head_of_government',
      bio: 'Guida l’ascesa manifatturiera e digitale dell’India con una diplomazia multivettoriale tra Occidente e BRICS+.',
      background: 'Già Primo Ministro statale e architetto di grandi riforme infrastrutturali.',
      competence: 85,
      loyalty: 95,
      charisma: 87,
      integrity: 77,
      ambition: 88,
      traits: ['charismatic_orator', 'pragmatic_industrialist'],
      tenureDays: 600,
    },
    {
      id: 'pol_356_economy',
      firstName: 'Ananya',
      lastName: 'Kulkarni',
      age: 53,
      gender: 'F',
      birthplace: 'Mumbai',
      partyId: 'in_bjp',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro delle Finanze',
      ministryId: 'economy',
      bio: 'Supervisiona la crescita al 6.5%, la digitalizzazione fiscale e i corridoi logistici e ferroviari nazionali.',
      background: 'Economista di Mumbai ed ex consigliera della Reserve Bank of India.',
      competence: 87,
      loyalty: 85,
      charisma: 74,
      integrity: 84,
      ambition: 68,
      traits: ['fiscal_hawk', 'pragmatic_industrialist'],
      tenureDays: 600,
    },
    {
      id: 'pol_356_foreign',
      firstName: 'Vikramaditya',
      lastName: 'Rao',
      age: 62,
      gender: 'M',
      birthplace: 'Hyderabad',
      partyId: 'independent',
      partyFallback: 'independent',
      roleTitle: 'Ministro degli Affari Esteri',
      ministryId: 'foreign',
      econAxis: 0.2,
      socialAxis: 0.25,
      greenAxis: 0.05,
      bio: 'Stratega diplomatico celebre per l’autonomia strategica indiana, capace di dialogare con Washington, Bruxelles e Mosca.',
      background: 'Diplomatico di carriera, già ambasciatore negli Stati Uniti e in Cina.',
      competence: 90,
      loyalty: 84,
      charisma: 82,
      integrity: 86,
      ambition: 60,
      traits: ['diplomatic_envoy'],
      tenureDays: 600,
    },
    {
      id: 'pol_356_defense',
      firstName: 'Arjun',
      lastName: 'Nair',
      age: 60,
      gender: 'M',
      birthplace: 'Kochi',
      partyId: 'in_bjp',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro della Difesa',
      ministryId: 'defense',
      bio: 'Potenzia la produzione bellica domestica, la flotta nell’Oceano Indiano e i satelliti di sorveglianza.',
      background: 'Ex ammiraglio e parlamentare con focus sull’industria aerospaziale.',
      competence: 84,
      loyalty: 86,
      charisma: 71,
      integrity: 82,
      ambition: 62,
      traits: ['defense_architect'],
      tenureDays: 600,
    },
    {
      id: 'pol_356_intelligence',
      firstName: 'Siddharth',
      lastName: 'Verma',
      age: 58,
      gender: 'M',
      birthplace: 'Nuova Delhi',
      partyId: 'independent',
      partyFallback: 'independent',
      roleTitle: 'Consigliere Sicurezza & Intelligence',
      ministryId: 'intelligence',
      econAxis: 0.05,
      socialAxis: 0.2,
      greenAxis: 0.0,
      bio: 'Coordina l’intelligence regionale, la sicurezza delle frontiere himalayane e la cyber-resilienza.',
      background: 'Veterano dell’Indian Police Service e analista strategico.',
      competence: 87,
      loyalty: 87,
      charisma: 61,
      integrity: 83,
      ambition: 49,
      traits: ['spymaster'],
      tenureDays: 600,
    },
  ],

  // BRASILE
  '076': [
    {
      id: 'pol_076_premier',
      firstName: 'Henrique',
      lastName: 'Vasconcelos',
      age: 59,
      gender: 'M',
      birthplace: 'Belo Horizonte',
      partyId: 'br_pt',
      partyFallback: 'lead_coalition',
      roleTitle: 'Presidente del Brasile',
      ministryId: 'head_of_government',
      bio: 'Combina programmi sociali, leadership climatica sull’Amazzonia e mediazione diplomatica tra Mercosur, UE e BRICS+.',
      background: 'Ex governatore statale e dirigente sindacale con lunga carriera al Congresso.',
      competence: 81,
      loyalty: 94,
      charisma: 86,
      integrity: 74,
      ambition: 85,
      traits: ['welfare_champion', 'charismatic_orator'],
      tenureDays: 1095,
    },
    {
      id: 'pol_076_economy',
      firstName: 'Camila',
      lastName: 'Nogueira',
      age: 51,
      gender: 'F',
      birthplace: 'San Paolo',
      partyId: 'br_cent',
      partyFallback: 'coalition',
      roleTitle: 'Ministro delle Finanze',
      ministryId: 'economy',
      bio: 'Economista riformista che difende la credibilità fiscale brasiliana e la semplificazione tributaria per industria e agroexport.',
      background: 'Ex direttrice economica a San Paolo e docente di finanza pubblica.',
      competence: 85,
      loyalty: 79,
      charisma: 73,
      integrity: 84,
      ambition: 70,
      traits: ['fiscal_hawk', 'pragmatic_industrialist'],
      tenureDays: 900,
    },
    {
      id: 'pol_076_foreign',
      firstName: 'Eduardo',
      lastName: 'Carvalho',
      age: 61,
      gender: 'M',
      birthplace: 'Rio de Janeiro',
      partyId: 'br_pt',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro degli Affari Esteri',
      ministryId: 'foreign',
      bio: 'Diplomatico di scuola Itamaraty impegnato negli accordi UE-Mercosur e nella cooperazione energetica sudamericana.',
      background: 'Ambasciatore brasiliano in Europa e presso l’OMC.',
      competence: 86,
      loyalty: 84,
      charisma: 77,
      integrity: 85,
      ambition: 58,
      traits: ['diplomatic_envoy'],
      tenureDays: 1095,
    },
    {
      id: 'pol_076_defense',
      firstName: 'Rodrigo',
      lastName: 'Teixeira',
      age: 58,
      gender: 'M',
      birthplace: 'Curitiba',
      partyId: 'br_cent',
      partyFallback: 'coalition',
      roleTitle: 'Ministro della Difesa',
      ministryId: 'defense',
      bio: 'Garantisce equilibrio istituzionale con le Forze Armate e guida la sorveglianza satellitare amazzonica e atlantica.',
      background: 'Già senatore e mediatore parlamentare sulla sicurezza nazionale.',
      competence: 80,
      loyalty: 81,
      charisma: 70,
      integrity: 80,
      ambition: 64,
      traits: ['defense_architect', 'backroom_broker'],
      tenureDays: 800,
    },
    {
      id: 'pol_076_intelligence',
      firstName: 'Fernanda',
      lastName: 'Almeida',
      age: 49,
      gender: 'F',
      birthplace: 'Brasilia',
      partyId: 'independent',
      partyFallback: 'independent',
      roleTitle: 'Direttrice Agenzia Intelligence (ABIN)',
      ministryId: 'intelligence',
      econAxis: 0.0,
      socialAxis: 0.0,
      greenAxis: 0.15,
      bio: 'Dirige la sicurezza cibernetica nazionale e il contrasto alle reti criminali transnazionali nel bacino amazzonico.',
      background: 'Ex delegata della Polizia Federale e specialista in sicurezza strategica.',
      competence: 84,
      loyalty: 83,
      charisma: 64,
      integrity: 85,
      ambition: 52,
      traits: ['spymaster'],
      tenureDays: 760,
    },
  ],

  // TURCHIA
  '792': [
    {
      id: 'pol_792_premier',
      firstName: 'Kemal',
      lastName: 'Demirci',
      age: 62,
      gender: 'M',
      birthplace: 'Bursa',
      partyId: 'tr_akp',
      partyFallback: 'lead_coalition',
      roleTitle: 'Presidente della Repubblica',
      ministryId: 'head_of_government',
      bio: 'Leader assertivo che proietta l’influenza turca tra Mediterraneo, Mar Nero e Medio Oriente spingendo l’industria della difesa.',
      background: 'Già sindaco metropolitano e leader di partito da oltre un decennio.',
      competence: 80,
      loyalty: 95,
      charisma: 86,
      integrity: 62,
      ambition: 92,
      traits: ['iron_chancellor', 'populist_tribune'],
      tenureDays: 950,
    },
    {
      id: 'pol_792_economy',
      firstName: 'Selin',
      lastName: 'Arslan',
      age: 48,
      gender: 'F',
      birthplace: 'Istanbul',
      partyId: 'independent',
      partyFallback: 'independent',
      roleTitle: 'Ministro del Tesoro e delle Finanze',
      ministryId: 'economy',
      econAxis: 0.25,
      socialAxis: 0.0,
      greenAxis: 0.05,
      bio: 'Economista ortodossa chiamata a domare l’inflazione turca e ripristinare la fiducia degli investitori esteri.',
      background: 'Ex economista capo presso banche d’investimento internazionali a Londra e Istanbul.',
      competence: 88,
      loyalty: 77,
      charisma: 70,
      integrity: 86,
      ambition: 58,
      traits: ['fiscal_hawk'],
      tenureDays: 520,
    },
    {
      id: 'pol_792_foreign',
      firstName: 'Burak',
      lastName: 'Yilmaz',
      age: 55,
      gender: 'M',
      birthplace: 'Ankara',
      partyId: 'tr_akp',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro degli Affari Esteri',
      ministryId: 'foreign',
      bio: 'Pragmatico mediatore tra NATO, UE, Russia e mondo arabo sui corridoi energetici e commerciali anatolici.',
      background: 'Già alto funzionario della sicurezza nazionale e diplomatico speciale.',
      competence: 85,
      loyalty: 88,
      charisma: 76,
      integrity: 74,
      ambition: 78,
      traits: ['diplomatic_envoy', 'spymaster'],
      tenureDays: 720,
    },
    {
      id: 'pol_792_defense',
      firstName: 'Murat',
      lastName: 'Kaya',
      age: 59,
      gender: 'M',
      birthplace: 'Smirne',
      partyId: 'tr_akp',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro della Difesa Nazionale',
      ministryId: 'defense',
      bio: 'Spinge l’export di droni, corvette e sistemi radar rendendo la Turchia un polo militare di primo piano.',
      background: 'Ex generale di corpo d’armata e direttore dell’industria della difesa.',
      competence: 85,
      loyalty: 87,
      charisma: 71,
      integrity: 75,
      ambition: 64,
      traits: ['defense_architect'],
      uniform: true,
      tenureDays: 720,
    },
    {
      id: 'pol_792_intelligence',
      firstName: 'Hakan',
      lastName: 'Celik',
      age: 53,
      gender: 'M',
      birthplace: 'Konya',
      partyId: 'tr_akp',
      partyFallback: 'lead_coalition',
      roleTitle: 'Direttore Organizzazione Intelligence (MIT)',
      ministryId: 'intelligence',
      bio: 'Coordina l’intelligence regionale nel Levante e nel Caucaso e la protezione delle rotte del gas.',
      background: 'Analista strategico e già vice-direttore dei servizi informativi.',
      competence: 84,
      loyalty: 89,
      charisma: 63,
      integrity: 70,
      ambition: 72,
      traits: ['spymaster'],
      tenureDays: 680,
    },
  ],

  // SPAGNA
  '724': [
    {
      id: 'pol_724_premier',
      firstName: 'Alejandro',
      lastName: 'Navarro',
      age: 51,
      gender: 'M',
      birthplace: 'Siviglia',
      partyId: 'es_psoe',
      partyFallback: 'lead_coalition',
      roleTitle: 'Presidente del Governo',
      ministryId: 'head_of_government',
      bio: 'Guida la coalizione progressista spagnola trainando crescita PIL, fotovoltaico, turismo ad alto valore e coesione europea.',
      background: 'Economista ed ex parlamentare socialista, leader di coalizione dal 2022.',
      competence: 83,
      loyalty: 94,
      charisma: 84,
      integrity: 78,
      ambition: 86,
      traits: ['charismatic_orator', 'green_visionary'],
      tenureDays: 780,
    },
    {
      id: 'pol_724_economy',
      firstName: 'Lucia',
      lastName: 'Morales',
      age: 47,
      gender: 'F',
      birthplace: 'Madrid',
      partyId: 'es_psoe',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro dell’Economia e Commercio',
      ministryId: 'economy',
      bio: 'Artigiana dell’attuazione dei fondi NextGen UE e della riduzione dello spread spagnolo.',
      background: 'Ex direttrice generale del Tesoro spagnolo e consulente OCSE.',
      competence: 87,
      loyalty: 84,
      charisma: 74,
      integrity: 86,
      ambition: 67,
      traits: ['pragmatic_industrialist', 'fiscal_hawk'],
      tenureDays: 650,
    },
    {
      id: 'pol_724_foreign',
      firstName: 'Javier',
      lastName: 'Castillo',
      age: 54,
      gender: 'M',
      birthplace: 'Valencia',
      partyId: 'es_psoe',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro degli Affari Esteri',
      ministryId: 'foreign',
      bio: 'Promuove il ponte strategico tra Unione Europea, America Latina e Nord Africa.',
      background: 'Diplomatico di carriera, già ambasciatore a Parigi e presso l’UE.',
      competence: 83,
      loyalty: 85,
      charisma: 77,
      integrity: 82,
      ambition: 66,
      traits: ['diplomatic_envoy'],
      tenureDays: 780,
    },
    {
      id: 'pol_724_defense',
      firstName: 'Carlos',
      lastName: 'Ortega',
      age: 58,
      gender: 'M',
      birthplace: 'Barcellona',
      partyId: 'es_psoe',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro della Difesa',
      ministryId: 'defense',
      bio: 'Sostiene la cantieristica navale spagnola e la cooperazione di difesa nel Mediterraneo occidentale.',
      background: 'Giurista amministrativo ed ex segretario di Stato alla Sicurezza.',
      competence: 81,
      loyalty: 83,
      charisma: 70,
      integrity: 83,
      ambition: 60,
      traits: ['defense_architect'],
      tenureDays: 720,
    },
    {
      id: 'pol_724_intelligence',
      firstName: 'Beatriz',
      lastName: 'Serrano',
      age: 52,
      gender: 'F',
      birthplace: 'Bilbao',
      partyId: 'independent',
      partyFallback: 'independent',
      roleTitle: 'Direttrice Centro Nazionale Intelligence (CNI)',
      ministryId: 'intelligence',
      econAxis: 0.0,
      socialAxis: -0.05,
      greenAxis: 0.05,
      bio: 'Esperto coordinamento antiterrorismo e difesa cibernetica delle interconnessioni iberiche.',
      background: 'Venticinque anni nei servizi informativi e di sicurezza europea.',
      competence: 85,
      loyalty: 84,
      charisma: 62,
      integrity: 87,
      ambition: 45,
      traits: ['spymaster'],
      tenureDays: 680,
    },
  ],

  // POLONIA
  '616': [
    {
      id: 'pol_616_premier',
      firstName: 'Marek',
      lastName: 'Zielinski',
      age: 58,
      gender: 'M',
      birthplace: 'Danzica',
      partyId: 'pl_ko',
      partyFallback: 'lead_coalition',
      roleTitle: 'Primo Ministro',
      ministryId: 'head_of_government',
      bio: 'Guida la coalizione europeista di Varsavia coniugando riarmo record sul fianco est NATO e rilancio degli investimenti UE.',
      background: 'Già leader parlamentare e alto rappresentante presso le istituzioni europee.',
      competence: 86,
      loyalty: 94,
      charisma: 82,
      integrity: 82,
      ambition: 84,
      traits: ['iron_chancellor', 'diplomatic_envoy'],
      tenureDays: 740,
    },
    {
      id: 'pol_616_economy',
      firstName: 'Agnieszka',
      lastName: 'Kowalska',
      age: 49,
      gender: 'F',
      birthplace: 'Cracovia',
      partyId: 'pl_ko',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro delle Finanze',
      ministryId: 'economy',
      bio: 'Equilibra una spesa difesa sopra il 4% del PIL con una crescita vigorosa e l’attrazione di investimenti industriali.',
      background: 'Economista finanziaria ed ex dirigente bancaria a Varsavia.',
      competence: 85,
      loyalty: 84,
      charisma: 72,
      integrity: 85,
      ambition: 67,
      traits: ['fiscal_hawk', 'pragmatic_industrialist'],
      tenureDays: 740,
    },
    {
      id: 'pol_616_foreign',
      firstName: 'Piotr',
      lastName: 'Nowakowski',
      age: 56,
      gender: 'M',
      birthplace: 'Varsavia',
      partyId: 'pl_ko',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro degli Affari Esteri',
      ministryId: 'foreign',
      bio: 'Voce autorevole nel triangolo di Weimar e nel sostegno politico e logistico all’Ucraina.',
      background: 'Storico, diplomatico ed ex presidente di commissione al Parlamento Europeo.',
      competence: 86,
      loyalty: 83,
      charisma: 80,
      integrity: 81,
      ambition: 75,
      traits: ['diplomatic_envoy'],
      tenureDays: 740,
    },
    {
      id: 'pol_616_defense',
      firstName: 'Tomasz',
      lastName: 'Wozniak',
      age: 52,
      gender: 'M',
      birthplace: 'Poznań',
      partyId: 'pl_td',
      partyFallback: 'coalition',
      roleTitle: 'Ministro della Difesa Nazionale',
      ministryId: 'defense',
      bio: 'Supervisiona l’ammodernamento corazzato e aereo che rende la Polonia il pilastro terrestre della NATO in Europa.',
      background: 'Leader centrista ed esperto di sicurezza territoriale.',
      competence: 85,
      loyalty: 81,
      charisma: 75,
      integrity: 83,
      ambition: 74,
      traits: ['defense_architect'],
      tenureDays: 740,
    },
    {
      id: 'pol_616_intelligence',
      firstName: 'Krzysztof',
      lastName: 'Mazur',
      age: 55,
      gender: 'M',
      birthplace: 'Breslavia',
      partyId: 'independent',
      partyFallback: 'independent',
      roleTitle: 'Coordinatore Servizi di Intelligence',
      ministryId: 'intelligence',
      econAxis: 0.1,
      socialAxis: 0.1,
      greenAxis: 0.0,
      bio: 'In prima linea contro sabotaggi ibridi, disinformazione e attacchi informatici alle reti ferroviarie ed elettriche.',
      background: 'Ex colonnello del controspionaggio militare polacco.',
      competence: 86,
      loyalty: 86,
      charisma: 60,
      integrity: 84,
      ambition: 48,
      traits: ['spymaster'],
      uniform: true,
      tenureDays: 700,
    },
  ],

  // ARABIA SAUDITA
  '682': [
    {
      id: 'pol_682_premier',
      firstName: 'Faisal',
      lastName: 'Al-Harbi',
      age: 44,
      gender: 'M',
      birthplace: 'Riad',
      partyId: 'p_682_3',
      partyFallback: 'lead_coalition',
      roleTitle: 'Principe Ereditario & Premier',
      ministryId: 'head_of_government',
      bio: 'Guida il piano di diversificazione industriale, energia solare su scala gigawatt e fondi sovrani globali.',
      background: 'Formatosi a Riad e all’estero, promotore delle grandi riforme infrastrutturali del Regno.',
      competence: 84,
      loyalty: 97,
      charisma: 84,
      integrity: 72,
      ambition: 93,
      traits: ['iron_chancellor', 'pragmatic_industrialist'],
      tenureDays: 1200,
    },
    {
      id: 'pol_682_economy',
      firstName: 'Tariq',
      lastName: 'Al-Mansour',
      age: 53,
      gender: 'M',
      birthplace: 'Gedda',
      partyId: 'p_682_2',
      partyFallback: 'coalition',
      roleTitle: 'Ministro delle Finanze e Investimenti',
      ministryId: 'economy',
      bio: 'Gestisce i bilanci sovrani, l’attrazione di capitali esteri e l’equilibrio tra rendita petrolifera e settori non-oil.',
      background: 'Ex amministratore di fondi sovrani e banchiere internazionale.',
      competence: 87,
      loyalty: 88,
      charisma: 72,
      integrity: 82,
      ambition: 64,
      traits: ['fiscal_hawk', 'energy_technocrat'],
      tenureDays: 980,
    },
    {
      id: 'pol_682_foreign',
      firstName: 'Khalid',
      lastName: 'Al-Dosari',
      age: 51,
      gender: 'M',
      birthplace: 'Riad',
      partyId: 'p_682_3',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro degli Affari Esteri',
      ministryId: 'foreign',
      bio: 'Conduce una diplomazia di distensione regionale tra Golfo, Washington, Pechino e capitali europee.',
      background: 'Diplomatico di carriera, già ambasciatore in Germania e Stati Uniti.',
      competence: 85,
      loyalty: 89,
      charisma: 78,
      integrity: 80,
      ambition: 62,
      traits: ['diplomatic_envoy'],
      tenureDays: 980,
    },
    {
      id: 'pol_682_defense',
      firstName: 'Nasser',
      lastName: 'Al-Qahtani',
      age: 48,
      gender: 'M',
      birthplace: 'Riad',
      partyId: 'p_682_3',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro della Difesa',
      ministryId: 'defense',
      bio: 'Coordina la difesa aerea del Golfo e i partenariati per la localizzazione dell’industria militare.',
      background: 'Ex pilota militare e alto funzionario del Consiglio di Sicurezza.',
      competence: 82,
      loyalty: 91,
      charisma: 73,
      integrity: 77,
      ambition: 68,
      traits: ['defense_architect'],
      uniform: true,
      tenureDays: 850,
    },
    {
      id: 'pol_682_intelligence',
      firstName: 'Omar',
      lastName: 'Al-Zahrani',
      age: 57,
      gender: 'M',
      birthplace: 'Dammam',
      partyId: 'p_682_3',
      partyFallback: 'lead_coalition',
      roleTitle: 'Capo della Presidenza Intelligence',
      ministryId: 'intelligence',
      bio: 'Protegge gli impianti energetici strategici e le rotte del Mar Rosso tramite sorveglianza avanzata.',
      background: 'Veterano della sicurezza nazionale e cyber-difesa energetica.',
      competence: 85,
      loyalty: 92,
      charisma: 60,
      integrity: 76,
      ambition: 54,
      traits: ['spymaster'],
      tenureDays: 900,
    },
  ],

  // ISRAELE
  '376': [
    {
      id: 'pol_376_premier',
      firstName: 'Yoni',
      lastName: 'Shapira',
      age: 59,
      gender: 'M',
      birthplace: 'Haifa',
      partyId: 'il_lik',
      partyFallback: 'lead_coalition',
      roleTitle: 'Primo Ministro',
      ministryId: 'head_of_government',
      bio: 'Guida una coalizione conservatrice concentrata su sicurezza nazionale, alta tecnologia della difesa ed export di gas.',
      background: 'Ex ministro della Difesa e veterano parlamentare della Knesset.',
      competence: 81,
      loyalty: 93,
      charisma: 82,
      integrity: 65,
      ambition: 90,
      traits: ['iron_chancellor', 'backroom_broker'],
      tenureDays: 680,
    },
    {
      id: 'pol_376_economy',
      firstName: 'Noa',
      lastName: 'Mizrahi',
      age: 48,
      gender: 'F',
      birthplace: 'Tel Aviv',
      partyId: 'il_lik',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro delle Finanze',
      ministryId: 'economy',
      bio: 'Gestisce l’equilibrio tra elevate spese per la sicurezza e la vitalità dell’ecosistema startup e semiconduttori.',
      background: 'Economista ed ex dirigente nel venture capital tecnologico.',
      competence: 84,
      loyalty: 81,
      charisma: 73,
      integrity: 79,
      ambition: 72,
      traits: ['fiscal_hawk', 'pragmatic_industrialist'],
      tenureDays: 520,
    },
    {
      id: 'pol_376_foreign',
      firstName: 'Eitan',
      lastName: 'Goldberg',
      age: 56,
      gender: 'M',
      birthplace: 'Gerusalemme',
      partyId: 'il_lik',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro degli Affari Esteri',
      ministryId: 'foreign',
      bio: 'Cura l’alleanza strategica con Washington, il dialogo energetico nel Mediterraneo orientale e gli Accordi regionali.',
      background: 'Ex ambasciatore e giurista internazionale.',
      competence: 82,
      loyalty: 83,
      charisma: 76,
      integrity: 76,
      ambition: 71,
      traits: ['diplomatic_envoy'],
      tenureDays: 500,
    },
    {
      id: 'pol_376_defense',
      firstName: 'Aviad',
      lastName: 'Carmi',
      age: 57,
      gender: 'M',
      birthplace: 'Beer Sheva',
      partyId: 'il_lik',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro della Difesa',
      ministryId: 'defense',
      bio: 'Supervisiona i sistemi antimissile multistrato, l’aeronautica e la prontezza operativa su più fronti.',
      background: 'Generale della riserva ed ex comandante di regione militare.',
      competence: 88,
      loyalty: 80,
      charisma: 75,
      integrity: 82,
      ambition: 74,
      traits: ['defense_architect'],
      uniform: true,
      tenureDays: 580,
    },
    {
      id: 'pol_376_intelligence',
      firstName: 'Doron',
      lastName: 'Levi',
      age: 54,
      gender: 'M',
      birthplace: 'Herzliya',
      partyId: 'independent',
      partyFallback: 'independent',
      roleTitle: 'Direttore Intelligence & Cyber',
      ministryId: 'intelligence',
      econAxis: 0.1,
      socialAxis: 0.15,
      greenAxis: 0.0,
      bio: 'Coordina l’intelligence tecnologica, la sicurezza informatica nazionale e la prevenzione di minacce regionali.',
      background: 'Ex comandante di unità cyber e analista di lungo corso.',
      competence: 90,
      loyalty: 86,
      charisma: 62,
      integrity: 84,
      ambition: 50,
      traits: ['spymaster'],
      uniform: true,
      tenureDays: 640,
    },
  ],

  // IRAN
  '364': [
    {
      id: 'pol_364_premier',
      firstName: 'Dariush',
      lastName: 'Karimi',
      age: 60,
      gender: 'M',
      birthplace: 'Isfahan',
      partyId: 'p_364_4',
      partyFallback: 'lead_coalition',
      roleTitle: 'Presidente della Repubblica',
      ministryId: 'head_of_government',
      bio: 'Cerca di stabilizzare inflazione e rete elettrica gestendo la pressione delle sanzioni e le intese con i partner BRICS+.',
      background: 'Ex governatore provinciale e parlamentare pragmatico.',
      competence: 77,
      loyalty: 90,
      charisma: 75,
      integrity: 68,
      ambition: 80,
      traits: ['backroom_broker', 'iron_chancellor'],
      tenureDays: 480,
    },
    {
      id: 'pol_364_economy',
      firstName: 'Farhad',
      lastName: 'Naderi',
      age: 55,
      gender: 'M',
      birthplace: 'Teheran',
      partyId: 'p_364_3',
      partyFallback: 'coalition',
      roleTitle: 'Ministro dell’Economia e Finanze',
      ministryId: 'economy',
      bio: 'Economista tecnico impegnato nel contenimento del carovita e negli scambi energetici in valute locali con Asia e Golfo.',
      background: 'Professore di economia monetaria e già vice-governatore bancario.',
      competence: 81,
      loyalty: 78,
      charisma: 64,
      integrity: 75,
      ambition: 58,
      traits: ['fiscal_hawk'],
      tenureDays: 480,
    },
    {
      id: 'pol_364_foreign',
      firstName: 'Bahram',
      lastName: 'Shirazi',
      age: 58,
      gender: 'M',
      birthplace: 'Shiraz',
      partyId: 'p_364_4',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro degli Affari Esteri',
      ministryId: 'foreign',
      bio: 'Negoziatore esperto impegnato nel dialogo con i vicini del Golfo, Pechino, Mosca e nei dossier nucleari.',
      background: 'Diplomatico di carriera con trent’anni di negoziati internazionali.',
      competence: 83,
      loyalty: 84,
      charisma: 74,
      integrity: 72,
      ambition: 64,
      traits: ['diplomatic_envoy'],
      tenureDays: 480,
    },
    {
      id: 'pol_364_defense',
      firstName: 'Reza',
      lastName: 'Rahimi',
      age: 62,
      gender: 'M',
      birthplace: 'Tabriz',
      partyId: 'p_364_4',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro della Difesa',
      ministryId: 'defense',
      bio: 'Sovrintende ai programmi missilistici, ai droni e alla difesa costiera dello Stretto di Hormuz.',
      background: 'Generale dell’aeronautica e dirigente dell’industria della difesa.',
      competence: 80,
      loyalty: 89,
      charisma: 66,
      integrity: 64,
      ambition: 67,
      traits: ['defense_architect'],
      uniform: true,
      tenureDays: 480,
    },
    {
      id: 'pol_364_intelligence',
      firstName: 'Amirhossein',
      lastName: 'Tehrani',
      age: 59,
      gender: 'M',
      birthplace: 'Teheran',
      partyId: 'p_364_4',
      partyFallback: 'lead_coalition',
      roleTitle: 'Ministro dell’Intelligence',
      ministryId: 'intelligence',
      bio: 'Gestisce sicurezza interna, protezione delle infrastrutture nucleari e cyber-operazioni difensive.',
      background: 'Alto funzionario del comparto sicurezza e controspionaggio.',
      competence: 82,
      loyalty: 90,
      charisma: 57,
      integrity: 60,
      ambition: 65,
      traits: ['spymaster', 'controversial_figure'],
      uniform: true,
      tenureDays: 480,
    },
  ],
};

// ============================================================================
// MINISTRY-SPECIFIC PROCEDURAL TEMPLATES
// ============================================================================

const MINISTRY_TRAITS: Record<MinistryId, PoliticianTraitId[]> = {
  head_of_government: ['iron_chancellor', 'charismatic_orator', 'backroom_broker', 'populist_tribune'],
  economy: ['fiscal_hawk', 'pragmatic_industrialist', 'backroom_broker'],
  foreign: ['diplomatic_envoy', 'charismatic_orator'],
  defense: ['defense_architect', 'iron_chancellor'],
  interior: ['iron_chancellor', 'populist_tribune', 'reformist_jurist', 'controversial_figure'],
  energy: ['energy_technocrat', 'green_visionary', 'pragmatic_industrialist'],
  health: ['welfare_champion', 'reformist_jurist'],
  justice: ['reformist_jurist', 'backroom_broker'],
  intelligence: ['spymaster', 'defense_architect'],
};

const MINISTRY_BACKGROUNDS: Record<MinistryId, string[]> = {
  head_of_government: [
    'Già presidente di commissione parlamentare e leader di coalizione con lunga esperienza istituzionale.',
    'Ex governatore regionale e figura centrale nella definizione dell’agenda nazionale.',
    'Esperto negoziatore parlamentare, alla guida del partito di maggioranza relativa.',
  ],
  economy: [
    'Economista macrofinanziario, già dirigente presso il Ministero del Tesoro e istituti bancari.',
    'Professore di finanza pubblica ed ex commissario alla competitività industriale.',
    'Manager d’impresa e analista fiscale specializzato in debito sovrano e commercio estero.',
  ],
  foreign: [
    'Diplomatico di carriera con incarichi da ambasciatore nelle principali capitali partner.',
    'Giurista internazionale ed ex capo delegazione nei vertici multilaterali.',
    'Specialista in geopolitica commerciale e relazioni strategiche regionali.',
  ],
  defense: [
    'Generale della riserva ed esperto di modernizzazione delle forze armate e logistica.',
    'Già presidente della commissione difesa e coordinatore dei programmi aerospaziali.',
    'Analista strategico con lunga esperienza nella cooperazione militare alleata.',
  ],
  interior: [
    'Ex prefetto e responsabile della sicurezza territoriale e della protezione civile.',
    'Giurista amministrativo con esperienza nel governo locale e nella gestione dell’ordine pubblico.',
    'Parlamentare esperto di sicurezza urbana e coordinamento delle forze di polizia.',
  ],
  energy: [
    'Ingegnere energetico con esperienza nella gestione di reti elettriche e impianti rinnovabili.',
    'Esperto di mercati del gas, interconnessioni transfrontaliere e transizione industriale.',
    'Dirigente del settore infrastrutture energetiche e sicurezza degli approvvigionamenti.',
  ],
  health: [
    'Medico e dirigente sanitario specializzato in politiche ospedaliere e prevenzione pubblica.',
    'Economista del welfare con esperienza nella riforma di sanità e previdenza.',
    'Già direttore di dipartimento sanitario regionale e ricercatore di salute pubblica.',
  ],
  justice: [
    'Ex magistrato e docente universitario di diritto costituzionale e amministrativo.',
    'Avvocato cassazionista impegnato nella digitalizzazione e trasparenza giudiziaria.',
    'Giurista riformatore con incarichi nella prevenzione della corruzione pubblica.',
  ],
  intelligence: [
    'Veterano degli apparati di sicurezza nazionali, specializzato in cyberdifesa e controspionaggio.',
    'Ex alto ufficiale dell’intelligence strategica e protezione delle infrastrutture critiche.',
    'Analista di sicurezza informatica e coordinatore delle unità antiterrorismo.',
  ],
};

function buildMinistryBio(
  ministryId: MinistryId,
  nationName: string,
  capital: string,
  partyName: string | null
): string {
  const affil = partyName ? `in quota ${partyName}` : 'con profilo tecnico indipendente';
  switch (ministryId) {
    case 'head_of_government':
      return `Guida l’esecutivo di ${nationName} da ${capital} ${affil}, coordinando la maggioranza e la strategia nazionale.`;
    case 'economy':
      return `Amministra conti pubblici, debito sovrano e politiche di crescita di ${nationName} ${affil}.`;
    case 'foreign':
      return `Rappresenta ${capital} nei tavoli bilaterali e multilaterali ${affil}, curando alleanze ed export.`;
    case 'defense':
      return `Dirige la strategia militare e la modernizzazione delle forze armate di ${nationName} ${affil}.`;
    case 'interior':
      return `Sovrintende a ordine pubblico, stabilità territoriale e gestione delle emergenze civili in ${nationName}.`;
    case 'energy':
      return `Pianifica la sicurezza elettrica, i cantieri energetici e la transizione industriale di ${nationName}.`;
    case 'health':
      return `Coordina il sistema sanitario e i programmi di tutela sociale per famiglie e lavoratori di ${nationName}.`;
    case 'justice':
      return `Presidia lo Stato di diritto, le riforme giudiziarie e gli standard di integrità istituzionale a ${capital}.`;
    case 'intelligence':
      return `Dirige l’intelligence strategica, il controspionaggio e la difesa cibernetica delle infrastrutture di ${nationName}.`;
  }
}

function resolveSeedParty(
  seed: HandcraftedSeed,
  parties: PoliticalParty[]
): PoliticalParty | null {
  if (seed.partyId === 'independent') return null;
  const exact = parties.find((p) => p.id === seed.partyId);
  if (exact) return exact;

  const coalition = parties.filter((p) => p.inCoalition).sort((a, b) => b.seats - a.seats);
  const opposition = parties.filter((p) => !p.inCoalition).sort((a, b) => b.seats - a.seats);

  switch (seed.partyFallback) {
    case 'lead_coalition':
      return coalition[0] ?? parties[0] ?? null;
    case 'coalition':
      return coalition[1] ?? coalition[0] ?? parties[0] ?? null;
    case 'lead_opposition':
      return opposition[0] ?? parties[parties.length - 1] ?? null;
    case 'opposition':
      return opposition[1] ?? opposition[0] ?? parties[parties.length - 1] ?? null;
    case 'independent':
      return null;
    default:
      return coalition[0] ?? parties[0] ?? null;
  }
}

function hydrateHandcraftedSeed(
  seed: HandcraftedSeed,
  culture: CultureKey,
  parties: PoliticalParty[],
  leaderTitle: string
): Politician {
  const party = resolveSeedParty(seed, parties);
  const econAxis = seed.econAxis ?? party?.econAxis ?? 0;
  const socialAxis = seed.socialAxis ?? party?.socialAxis ?? 0;
  const greenAxis = seed.greenAxis ?? party?.greenAxis ?? 0;

  return {
    id: seed.id,
    firstName: seed.firstName,
    lastName: seed.lastName,
    age: seed.age,
    gender: seed.gender,
    birthplace: seed.birthplace,
    partyId: party ? party.id : 'independent',
    roleTitle:
      seed.ministryId === 'head_of_government'
        ? leaderTitle || seed.roleTitle
        : seed.roleTitle,
    ministryId: seed.ministryId,
    ideologyLabel: deriveIdeologyLabel(econAxis, socialAxis, greenAxis),
    econAxis,
    socialAxis,
    greenAxis,
    bio: seed.bio,
    background: seed.background,
    competence: seed.competence,
    loyalty: seed.loyalty,
    charisma: seed.charisma,
    integrity: seed.integrity,
    ambition: seed.ambition,
    traits: seed.traits,
    portrait: buildPortraitSpec(seed.id, culture, seed.gender, seed.age, Boolean(seed.uniform)),
    portraitKey: seed.portraitKey,
    tenureDays: seed.tenureDays,
  };
}

function pickUniqueName(
  seedBase: string,
  salt: number,
  culture: CultureKey,
  gender: 'M' | 'F',
  usedNames: Set<string>
): { firstName: string; lastName: string } {
  const pool = CULTURE_POOLS[culture];
  const firstPool = gender === 'F' ? pool.femaleFirst : pool.maleFirst;
  for (let attempt = 0; attempt < 24; attempt++) {
    const firstName = seededPick(seedBase, salt + attempt * 31, firstPool);
    const lastName = seededPick(seedBase, salt + 7 + attempt * 37, pool.lastNames);
    const full = `${firstName} ${lastName}`;
    if (!usedNames.has(full)) {
      usedNames.add(full);
      return { firstName, lastName };
    }
  }
  const firstName = firstPool[0];
  const lastName = pool.lastNames[usedNames.size % pool.lastNames.length];
  usedNames.add(`${firstName} ${lastName}`);
  return { firstName, lastName };
}

export function generateProceduralPolitician(opts: {
  id: string;
  isoNum: string;
  nationName: string;
  capital: string;
  continent: string;
  leaderTitle: string;
  ministryId: MinistryId | null;
  party: PoliticalParty | null;
  isMajor: boolean;
  usedNames: Set<string>;
  salt: number;
  forceTechnocrat?: boolean;
  preferredMinistryForBio?: MinistryId;
}): Politician {
  const culture = resolveCulture(opts.isoNum, opts.continent);
  const pool = CULTURE_POOLS[culture];
  const seed = `${opts.isoNum}:${opts.id}:${opts.salt}`;

  const femaleRate =
    culture === 'nordic' || culture === 'germanic' || culture === 'france' || culture === 'anglo' || culture === 'italy'
      ? 0.42
      : culture === 'arabic_mena' || culture === 'persian_central'
        ? 0.22
        : 0.34;
  const gender: 'M' | 'F' = seededFloat(seed, 1) < femaleRate ? 'F' : 'M';
  const { firstName, lastName } = pickUniqueName(seed, 3, culture, gender, opts.usedNames);

  const ageMin = opts.ministryId === 'head_of_government' ? 46 : opts.forceTechnocrat ? 44 : 38;
  const ageMax = opts.ministryId === 'head_of_government' ? 68 : 66;
  const age = seededInt(seed, 5, ageMin, ageMax);

  const birthplace =
    seededFloat(seed, 6) < 0.42 && opts.capital && !opts.capital.startsWith('Capitale (')
      ? opts.capital
      : seededPick(seed, 7, pool.cities);

  const party = opts.forceTechnocrat ? null : opts.party;
  const econAxis = party
    ? clamp(Math.round((party.econAxis + (seededFloat(seed, 8) - 0.5) * 0.14) * 100) / 100, -1, 1)
    : Math.round((seededFloat(seed, 8) - 0.5) * 0.22 * 100) / 100;
  const socialAxis = party
    ? clamp(Math.round((party.socialAxis + (seededFloat(seed, 9) - 0.5) * 0.14) * 100) / 100, -1, 1)
    : Math.round((seededFloat(seed, 9) - 0.5) * 0.2 * 100) / 100;
  const greenAxis = party
    ? clamp(Math.round((party.greenAxis + (seededFloat(seed, 10) - 0.5) * 0.16) * 100) / 100, -1, 1)
    : Math.round((seededFloat(seed, 10) - 0.5) * 0.24 * 100) / 100;

  const majorBonus = opts.isMajor ? 6 : 0;
  const competence = opts.forceTechnocrat
    ? seededInt(seed, 21, 76, 92)
    : clamp(seededInt(seed, 21, 56, 84) + majorBonus, 45, 95);
  const loyalty = opts.ministryId === 'head_of_government'
    ? seededInt(seed, 22, 90, 98)
    : opts.forceTechnocrat
      ? seededInt(seed, 22, 72, 86)
      : seededInt(seed, 22, 58, 88);
  const charisma = opts.ministryId === 'head_of_government'
    ? seededInt(seed, 23, 68, 90)
    : opts.forceTechnocrat
      ? seededInt(seed, 23, 52, 74)
      : seededInt(seed, 23, 50, 86);
  const integrity = opts.forceTechnocrat
    ? seededInt(seed, 24, 78, 94)
    : clamp(seededInt(seed, 24, 52, 86) + (opts.isMajor ? 3 : 0), 40, 95);
  const ambition = opts.ministryId === 'head_of_government'
    ? seededInt(seed, 25, 76, 94)
    : opts.forceTechnocrat
      ? seededInt(seed, 25, 38, 62)
      : seededInt(seed, 25, 48, 88);

  const traitContext: MinistryId =
    opts.ministryId ?? opts.preferredMinistryForBio ?? 'economy';
  const primaryPool = MINISTRY_TRAITS[traitContext];
  const primaryTrait = seededPick(seed, 26, primaryPool);
  const traits: PoliticianTraitId[] = [primaryTrait];

  // Give major leaders & technocrats a second complementary trait
  if (opts.ministryId === 'head_of_government' || opts.forceTechnocrat || seededFloat(seed, 27) < 0.38) {
    let secondTrait: PoliticianTraitId | null = null;
    if (opts.forceTechnocrat) {
      if (traitContext === 'economy') secondTrait = 'pragmatic_industrialist';
      else if (traitContext === 'energy') secondTrait = 'green_visionary';
      else if (traitContext === 'justice') secondTrait = 'fiscal_hawk';
      else if (traitContext === 'health') secondTrait = 'reformist_jurist';
      else secondTrait = 'pragmatic_industrialist';
    } else if (greenAxis >= 0.55) {
      secondTrait = 'green_visionary';
    } else if (econAxis <= -0.45) {
      secondTrait = 'welfare_champion';
    } else if (econAxis >= 0.55) {
      secondTrait = 'fiscal_hawk';
    } else if (integrity < 58) {
      secondTrait = 'controversial_figure';
    } else {
      secondTrait = seededPick(seed, 28, [
        'pragmatic_industrialist',
        'charismatic_orator',
        'backroom_broker',
        'diplomatic_envoy',
      ]);
    }
    if (secondTrait && !traits.includes(secondTrait)) {
      traits.push(secondTrait);
    }
  }

  const isMilitaryUniform =
    (opts.ministryId === 'defense' && seededFloat(seed, 29) < 0.45) ||
    (opts.ministryId === 'intelligence' && seededFloat(seed, 30) < 0.55) ||
    (opts.forceTechnocrat &&
      (opts.preferredMinistryForBio === 'defense' || opts.preferredMinistryForBio === 'intelligence'));

  const roleTitle = opts.ministryId
    ? buildMinistryRoleTitle(opts.ministryId, opts.leaderTitle)
    : opts.forceTechnocrat
      ? opts.preferredMinistryForBio
        ? `Tecnocrate Indipendente (${MINISTRY_META[opts.preferredMinistryForBio].shortLabel})`
        : 'Tecnocrate Indipendente di Alto Profilo'
      : party
        ? party.inCoalition
          ? `Capogruppo parlamentare ${party.shortName}`
          : `Leader ${party.shortName} (Opposizione)`
        : 'Esperto Istituzionale Indipendente';

  const bio = opts.ministryId
    ? buildMinistryBio(opts.ministryId, opts.nationName, opts.capital, party ? party.name : null)
    : opts.forceTechnocrat
      ? `Profilo tecnico indipendente specializzato in ${MINISTRY_META[traitContext].label.toLowerCase()}, disponibile per incarichi di governo in ${opts.nationName}.`
      : party
        ? party.inCoalition
          ? `Esponente di spicco di ${party.name}, coordina la linea parlamentare della maggioranza a ${opts.capital}.`
          : `Figura di riferimento dell’opposizione per ${party.name}, pronto a guidare un’alternativa di governo in ${opts.nationName}.`
        : `Consigliere strategico indipendente attivo presso le istituzioni di ${opts.capital}.`;

  const background = seededPick(seed, 31, MINISTRY_BACKGROUNDS[traitContext]);

  return {
    id: opts.id,
    firstName,
    lastName,
    age,
    gender,
    birthplace,
    partyId: party ? party.id : 'independent',
    roleTitle,
    ministryId: opts.ministryId,
    ideologyLabel: deriveIdeologyLabel(econAxis, socialAxis, greenAxis),
    econAxis,
    socialAxis,
    greenAxis,
    bio,
    background,
    competence,
    loyalty,
    charisma,
    integrity,
    ambition,
    traits,
    portrait: buildPortraitSpec(seed, culture, gender, age, isMilitaryUniform),
    tenureDays: opts.ministryId ? seededInt(seed, 32, 180, 720) : 0,
  };
}

// ============================================================================
// MAIN NATION POLITICIAN GENERATOR
// ============================================================================

export function generateNationPoliticians(
  nation: Pick<
    Nation,
    'isoNum' | 'iso2' | 'name' | 'capital' | 'continent' | 'leaderTitle' | 'parties' | 'isMajor'
  >
): Politician[] {
  const culture = resolveCulture(nation.isoNum, nation.continent);
  const parties = nation.parties ?? [];
  const coalitionParties = [...parties]
    .filter((p) => p.inCoalition)
    .sort((a, b) => b.seats - a.seats);
  const oppositionParties = [...parties]
    .filter((p) => !p.inCoalition)
    .sort((a, b) => b.seats - a.seats);

  const roster: Politician[] = [];
  const usedNames = new Set<string>();
  const filledMinistries = new Set<MinistryId>();

  // 1. Handcrafted flagship rosters (Italia full 17 + Top 16 global powers)
  const handcraftedSeeds =
    nation.isoNum === '380' ? ITALY_ROSTER_SEEDS : GLOBAL_POWER_SEEDS[nation.isoNum];

  if (handcraftedSeeds) {
    for (const seed of handcraftedSeeds) {
      const hydrated = hydrateHandcraftedSeed(seed, culture, parties, nation.leaderTitle);
      roster.push(hydrated);
      usedNames.add(`${hydrated.firstName} ${hydrated.lastName}`);
      if (hydrated.ministryId) {
        filledMinistries.add(hydrated.ministryId);
      }
    }
  }

  // 2. Ensure ALL 9 ministries are staffed at start
  const coalitionPool = coalitionParties.length > 0 ? coalitionParties : parties;
  for (let idx = 0; idx < MINISTRY_ORDER.length; idx++) {
    const mId = MINISTRY_ORDER[idx];
    if (filledMinistries.has(mId)) continue;

    // Intelligence and sometimes Economy/Health/Energy are often staffed by independent technocrats
    const useTechnocrat =
      (mId === 'intelligence' && seededFloat(nation.isoNum, 400 + idx) < 0.7) ||
      (mId === 'health' && seededFloat(nation.isoNum, 410 + idx) < 0.35);

    let assignedParty: PoliticalParty | null = null;
    if (!useTechnocrat && coalitionPool.length > 0) {
      if (mId === 'head_of_government') {
        assignedParty = coalitionPool[0];
      } else {
        assignedParty = coalitionPool[idx % coalitionPool.length];
      }
    }

    const pol = generateProceduralPolitician({
      id: `pol_${nation.isoNum}_min_${mId}`,
      isoNum: nation.isoNum,
      nationName: nation.name,
      capital: nation.capital,
      continent: nation.continent,
      leaderTitle: nation.leaderTitle,
      ministryId: mId,
      party: assignedParty,
      isMajor: nation.isMajor,
      usedNames,
      salt: 100 + idx * 17,
      forceTechnocrat: useTechnocrat,
    });
    roster.push(pol);
    filledMinistries.add(mId);
  }

  // 3. Ensure every opposition party has a recognizable leader in reserve,
  //    plus coalition reserve heavyweights and independent technocrats (5–6+ in reserve)
  const representedParties = new Set(roster.map((p) => p.partyId));
  let reserveCounter = 1;

  for (const opp of oppositionParties) {
    if (representedParties.has(opp.id)) continue;
    const leader = generateProceduralPolitician({
      id: `pol_${nation.isoNum}_opp_${opp.id}`,
      isoNum: nation.isoNum,
      nationName: nation.name,
      capital: nation.capital,
      continent: nation.continent,
      leaderTitle: nation.leaderTitle,
      ministryId: null,
      party: opp,
      isMajor: nation.isMajor,
      usedNames,
      salt: 300 + reserveCounter * 23,
      preferredMinistryForBio:
        opp.greenAxis >= 0.6 ? 'energy' : opp.econAxis <= -0.4 ? 'health' : 'economy',
    });
    leader.charisma = clamp(leader.charisma + 6, 55, 92);
    leader.ambition = clamp(leader.ambition + 8, 62, 95);
    roster.push(leader);
    representedParties.add(opp.id);
    reserveCounter++;
  }

  // Add at least 1–2 coalition reserve figures and 2 independent technocrats so the player always has rich appointment choices
  const targetMinRoster = nation.isoNum === '380' ? 17 : 15;
  const reserveSpecialties: MinistryId[] = ['economy', 'energy', 'foreign', 'health', 'justice', 'defense'];

  let extraIdx = 0;
  while (roster.length < targetMinRoster && extraIdx < 10) {
    const isTech = extraIdx % 2 === 0;
    const party = isTech
      ? null
      : coalitionPool.length > 0
        ? coalitionPool[extraIdx % coalitionPool.length]
        : null;
    const specialty = reserveSpecialties[extraIdx % reserveSpecialties.length];

    const pol = generateProceduralPolitician({
      id: `pol_${nation.isoNum}_res_${extraIdx + 1}`,
      isoNum: nation.isoNum,
      nationName: nation.name,
      capital: nation.capital,
      continent: nation.continent,
      leaderTitle: nation.leaderTitle,
      ministryId: null,
      party,
      isMajor: nation.isMajor,
      usedNames,
      salt: 600 + extraIdx * 29,
      forceTechnocrat: isTech,
      preferredMinistryForBio: specialty,
    });
    roster.push(pol);
    extraIdx++;
  }

  return roster;
}

// ============================================================================
// PUBLIC ACCESSORS
// ============================================================================

export function ensureNationPoliticians(nation: Nation): Politician[] {
  if (nation.politicians && nation.politicians.length > 0) {
    return nation.politicians;
  }
  return generateNationPoliticians(nation);
}

export function getCabinetMap(nation: Nation): Record<MinistryId, Politician | null> {
  const map: Record<MinistryId, Politician | null> = {
    head_of_government: null,
    economy: null,
    foreign: null,
    defense: null,
    interior: null,
    energy: null,
    health: null,
    justice: null,
    intelligence: null,
  };
  const politicians = ensureNationPoliticians(nation);
  for (let i = 0; i < politicians.length; i++) {
    const p = politicians[i];
    if (p.ministryId && map[p.ministryId] === null) {
      map[p.ministryId] = p;
    }
  }
  return map;
}

export function getHeadOfGovernment(nation: Nation): Politician | null {
  const politicians = ensureNationPoliticians(nation);
  for (let i = 0; i < politicians.length; i++) {
    if (politicians[i].ministryId === 'head_of_government') {
      return politicians[i];
    }
  }
  return null;
}
