import {
  CounterIntelPosture,
  CovertOpType,
  DossierTier,
  IntelBudgetLevel,
  IntelligenceSpecialty,
} from '../engine/types';

export interface IntelligenceAgencyBlueprint {
  isoNum: string;
  agencyId: string;
  acronym: string;
  fullName: string;
  headquarters: string;
  specialty: IntelligenceSpecialty;
  description: string;
  cultureKey: OperativeCultureKey;
}

export type OperativeCultureKey =
  | 'italy'
  | 'anglo'
  | 'france'
  | 'germanic'
  | 'nordic'
  | 'hispanic'
  | 'lusophone'
  | 'slavic_east'
  | 'europe_central'
  | 'turkey'
  | 'israel'
  | 'arabic_mena'
  | 'persian_central'
  | 'east_asia'
  | 'japan'
  | 'south_asia'
  | 'southeast_asia'
  | 'africa';

export interface OperativeNamePool {
  firstNames: readonly string[];
  lastNames: readonly string[];
  codenames: readonly string[];
}

export const SPECIALTY_LABELS_IT: Record<IntelligenceSpecialty, string> = {
  humint: 'HUMINT & Reti Umane',
  sigint: 'SIGINT & Cyber',
  sabotage: 'Operazioni Speciali & Sabotaggio',
  counterintel: 'Controspionaggio & Sicurezza',
};

export const DOSSIER_TIER_LABELS_IT: Record<DossierTier, string> = {
  none: 'Nessuno',
  basic: 'Base',
  detailed: 'Dettagliato',
  compromat: 'Compromat',
};

export interface IntelBudgetConfig {
  level: IntelBudgetLevel;
  label: string;
  monthlyCostB: number;
  monthlyIntelPoints: number;
  opBonusPct: number;
  maxConcurrentOps: number;
  description: string;
}

export const BUDGET_ORDER: IntelBudgetLevel[] = [
  'minimal',
  'standard',
  'expanded',
  'wartime',
];

export const INTEL_BUDGET_CONFIGS: Record<IntelBudgetLevel, IntelBudgetConfig> = {
  minimal: {
    level: 'minimal',
    label: 'Minimo',
    monthlyCostB: 0.2,
    monthlyIntelPoints: 4,
    opBonusPct: -10,
    maxConcurrentOps: 2,
    description:
      'Copertura essenziale delle sedi operative e monitoraggio di base: riduce la spesa ma penalizza missioni offensive e rastrellamenti (-10%).',
  },
  standard: {
    level: 'standard',
    label: 'Ordinario',
    monthlyCostB: 0.6,
    monthlyIntelPoints: 8,
    opBonusPct: 0,
    maxConcurrentOps: 3,
    description:
      'Bilancio equilibrato per analisi strategica, reti diplomatiche coperte e controspionaggio continuativo.',
  },
  expanded: {
    level: 'expanded',
    label: 'Potenziato',
    monthlyCostB: 1.4,
    monthlyIntelPoints: 13,
    opBonusPct: 12,
    maxConcurrentOps: 3,
    description:
      'Finanziamento rafforzato per cellule all’estero, intercettazione SIGINT e operazioni coperte (+12% efficacia).',
  },
  wartime: {
    level: 'wartime',
    label: 'Emergenza Bellica',
    monthlyCostB: 2.5,
    monthlyIntelPoints: 18,
    opBonusPct: 22,
    maxConcurrentOps: 4,
    description:
      'Mobilitazione integrale dell’apparato informativo: fino a 4 operazioni simultanee e +22% di efficacia operativa.',
  },
};

export interface CounterIntelPostureConfig {
  posture: CounterIntelPosture;
  label: string;
  monthlyIntelCost: number;
  detectionBonusPct: number;
  coverDecayPerMonth: number;
  protectsStability: boolean;
  description: string;
}

export const POSTURE_ORDER: CounterIntelPosture[] = ['passive', 'vigilant', 'lockdown'];

export const COUNTER_INTEL_POSTURE_CONFIGS: Record<
  CounterIntelPosture,
  CounterIntelPostureConfig
> = {
  passive: {
    posture: 'passive',
    label: 'Passiva',
    monthlyIntelCost: 0,
    detectionBonusPct: 0,
    coverDecayPerMonth: 0,
    protectsStability: false,
    description:
      'Sorveglianza ordinaria senza consumo mensile di Punti Intelligence. Rilevamento standard.',
  },
  vigilant: {
    posture: 'vigilant',
    label: 'Vigilante',
    monthlyIntelCost: 2,
    detectionBonusPct: 18,
    coverDecayPerMonth: 15,
    protectsStability: false,
    description:
      'Controlli incrociati su reti e comunicazioni (-2 IP/mese): +18% probabilità di intercettazione ed erosione copertura straniera.',
  },
  lockdown: {
    posture: 'lockdown',
    label: 'Allerta Massima',
    monthlyIntelCost: 5,
    detectionBonusPct: 35,
    coverDecayPerMonth: 30,
    protectsStability: true,
    description:
      'Protocollo di chiusura nazionale (-5 IP/mese): +35% intercettazione, forte logoramento delle cellule estere e scudo sulla stabilità.',
  },
};

export interface CovertOpBlueprint {
  type: CovertOpType;
  title: string;
  shortLabel: string;
  category: 'network' | 'dossier' | 'sabotage' | 'influence';
  description: string;
  effectsSummary: string;
  minInfiltration: number;
  minDossierLevel: number;
  durationDays: number;
  intelPointsCost: number;
  treasuryCostB: number;
  politicalCost: number;
  baseSuccessPct: number;
  baseDetectionPct: number;
  cooldownDays: number;
}

export const COVERT_OP_ORDER: CovertOpType[] = [
  'infiltrate_network',
  'extract_dossier',
  'disinformation_unrest',
  'grid_sabotage',
  'industrial_cyber_sabotage',
  'military_sabotage',
  'leak_compromat',
];

export const COVERT_OPERATIONS: Record<CovertOpType, CovertOpBlueprint> = {
  infiltrate_network: {
    type: 'infiltrate_network',
    title: 'Infiltrazione Rete',
    shortLabel: 'Infiltrazione',
    category: 'network',
    description:
      'Invia informatori sotto copertura diplomatica o commerciale per impiantare o potenziare una rete clandestina nel Paese bersaglio.',
    effectsSummary: 'Crea o potenzia la rete (+22 Forza, +18 Infiltrazione, Copertura 75 se nuova)',
    minInfiltration: 0,
    minDossierLevel: 0,
    durationDays: 12,
    intelPointsCost: 10,
    treasuryCostB: 0.2,
    politicalCost: 2,
    baseSuccessPct: 82,
    baseDetectionPct: 14,
    cooldownDays: 15,
  },
  extract_dossier: {
    type: 'extract_dossier',
    title: 'Raccolta Dossier',
    shortLabel: 'Dossier',
    category: 'dossier',
    description:
      'Acquisisce cablogrammi riservati, dati militari e vulnerabilità interne dell’esecutivo avversario aggiornando il Dossier Segreto.',
    effectsSummary: '+28 Livello Dossier e aggiornamento prove/vulnerabilità strategiche',
    minInfiltration: 15,
    minDossierLevel: 0,
    durationDays: 15,
    intelPointsCost: 12,
    treasuryCostB: 0.2,
    politicalCost: 2,
    baseSuccessPct: 78,
    baseDetectionPct: 16,
    cooldownDays: 18,
  },
  disinformation_unrest: {
    type: 'disinformation_unrest',
    title: 'Campagna Disinformazione',
    shortLabel: 'Disinformazione',
    category: 'influence',
    description:
      'Coordina reti mediatiche anonime e campagne psicologiche per amplificare fratture sociali e logorare la tenuta del governo bersaglio.',
    effectsSummary: 'Bersaglio: +7 Tensioni sociali, -4.5% Consenso, -3.5 Stabilità',
    minInfiltration: 25,
    minDossierLevel: 0,
    durationDays: 18,
    intelPointsCost: 16,
    treasuryCostB: 0.4,
    politicalCost: 4,
    baseSuccessPct: 70,
    baseDetectionPct: 24,
    cooldownDays: 30,
  },
  grid_sabotage: {
    type: 'grid_sabotage',
    title: 'Sabotaggio Rete Elettrica',
    shortLabel: 'Sabotaggio Rete',
    category: 'sabotage',
    description:
      'Colpisce sottostazioni ad alta tensione e nodi SCADA energetici, provocando blackout mirati e rallentando i cantieri elettrici.',
    effectsSummary: '25 gg di crisi elettrica (0.84x fornitura GW, +12 prezzo) e cantieri +10 gg',
    minInfiltration: 35,
    minDossierLevel: 25,
    durationDays: 20,
    intelPointsCost: 22,
    treasuryCostB: 0.8,
    politicalCost: 6,
    baseSuccessPct: 62,
    baseDetectionPct: 30,
    cooldownDays: 45,
  },
  industrial_cyber_sabotage: {
    type: 'industrial_cyber_sabotage',
    title: 'Sabotaggio Cyber & Industriale',
    shortLabel: 'Cyber Industriale',
    category: 'sabotage',
    description:
      'Inietta malware distruttivi nei distretti manifatturieri, nella logistica portuale e nei centri di ricerca tecnologica del bersaglio.',
    effectsSummary: '25 gg di intrusione cyber (-6% manifattura/tech, -2.5 infrastrutture, -12 ricerca)',
    minInfiltration: 35,
    minDossierLevel: 25,
    durationDays: 20,
    intelPointsCost: 20,
    treasuryCostB: 0.7,
    politicalCost: 5,
    baseSuccessPct: 64,
    baseDetectionPct: 28,
    cooldownDays: 45,
  },
  military_sabotage: {
    type: 'military_sabotage',
    title: 'Sabotaggio Logistico Militare',
    shortLabel: 'Sabotaggio Militare',
    category: 'sabotage',
    description:
      'Neutralizza depositi munizioni, comandi tattici e catene logistiche delle forze armate avversarie, favorendo eventuali fronti attivi.',
    effectsSummary: 'Bersaglio: -6 Forze Terra/Aria/Mare, -4 Forza Militare; +6 avanzamento fronte bellico',
    minInfiltration: 40,
    minDossierLevel: 35,
    durationDays: 22,
    intelPointsCost: 24,
    treasuryCostB: 0.9,
    politicalCost: 6,
    baseSuccessPct: 58,
    baseDetectionPct: 32,
    cooldownDays: 45,
  },
  leak_compromat: {
    type: 'leak_compromat',
    title: 'Operazione Compromat',
    shortLabel: 'Compromat',
    category: 'influence',
    description:
      'Diffonde materiale compromettente verificato su un membro dell’esecutivo avversario, scatenando una crisi politica interna.',
    effectsSummary: 'Bersaglio: -6 Stabilità, -10 Capitale Politico e scandalo ministeriale attivo',
    minInfiltration: 30,
    minDossierLevel: 70,
    durationDays: 14,
    intelPointsCost: 25,
    treasuryCostB: 0.5,
    politicalCost: 6,
    baseSuccessPct: 68,
    baseDetectionPct: 26,
    cooldownDays: 60,
  },
};

// Strictly fictional operative names & codenames — zero real-world directors, agents, or politicians
export const FICTIONAL_OPERATIVE_NAMES: Record<OperativeCultureKey, OperativeNamePool> = {
  italy: {
    firstNames: [
      'Valerio', 'Mirko', 'Dario', 'Gabriele', 'Samuele', 'Jacopo', 'Niccolò', 'Pietro',
      'Caterina', 'Livia', 'Agnese', 'Teresa', 'costanza', 'Miriam', 'Serena', 'Nadia',
    ].map((n) => n.charAt(0).toUpperCase() + n.slice(1)),
    lastNames: [
      'Brambilla', 'Valli', 'Neri', 'Mazza', 'Piras', 'Sanna', 'Gatti', 'Villa',
      'Bianchi', 'Coppola', 'Puglisi', 'Testa', 'Moro', 'Carli', 'Parisi', 'Monti',
    ],
    codenames: ['VESPRO', 'LIBECCIO', 'FALCO', 'TRAMONTANA', 'BOREA', 'CORSARO', 'SCUDO', 'OMBRA'],
  },
  anglo: {
    firstNames: [
      'Gareth', 'Malcolm', 'Trevor', 'Alistair', 'Owen', 'Rowan', 'Declan', 'Colin',
      'Harriet', 'Imogen', 'Nora', 'Tessa', 'Maeve', 'Phoebe', 'Bridget', 'Audrey',
    ],
    lastNames: [
      'Vance', 'Mercer', 'Whitaker', 'Hollis', 'Kerr', 'Finch', 'Bramwell', 'Aldridge',
      'Redmond', 'Sutton', 'Fletcher', 'Carmichael', 'Ashford', 'Waverly', 'Donovan', 'Corbett',
    ],
    codenames: ['LANTERN', 'KESTREL', 'THISTLE', 'MERIDIAN', 'HARBOR', 'COBALT', 'VANGUARD', 'CIPHER'],
  },
  france: {
    firstNames: [
      'Bastien', 'Cédric', 'Rémi', 'Thibault', 'Gaspard', 'Sylvain', 'Yannick', 'Armand',
      'Solène', 'Amélie', 'Delphine', 'Margaux', 'Maëlle', 'Coralie', 'Noémie', 'Bérénice',
    ],
    lastNames: [
      'Delacroix', 'Chabrol', 'Vasseur', 'Lemaire', 'Bouchard', 'Roussel', 'Perrot', 'Gauthier',
      'Beaumont', 'Delmas', 'Lacombe', 'Pelletier', 'Caron', 'Mallet', 'Tessier', 'Arnaud',
    ],
    codenames: ['MISTRAL', 'PANTHÈRE', 'BRUME', 'AIGLON', 'SABLE', 'VERGLAS', 'HORIZON', 'CORVUS'],
  },
  germanic: {
    firstNames: [
      'Bastian', 'Hendrik', 'Jannis', 'Torben', 'Moritz', 'Fabian', 'Konrad', 'Leander',
      'Anja', 'Katrin', 'Birgit', 'Wiebke', 'Mareike', 'Svenja', 'Franziska', 'Tabea',
    ],
    lastNames: [
      'Krieger', 'Baumann', 'Breitner', 'Dorn', 'Eichhorn', 'Fink', 'Geiger', 'Hahn',
      'Kessler', 'Lenz', 'Meister', 'Neubert', 'Pfeiffer', 'Reuter', 'Steiner', 'Winkler',
    ],
    codenames: ['AMBER', 'FALKE', 'NORDWIND', 'KRONOS', 'EISEN', 'GRANIT', 'SPEKTRUM', 'WACHT'],
  },
  nordic: {
    firstNames: [
      'Aksel', 'Kasper', 'Mikkel', 'Sander', 'Torstein', 'Einar', 'Oskar', 'Joonas',
      'Astrid', 'Ingrid', 'Signe', 'Tuuli', 'Linnea', 'Freja', 'Kirsten', 'Maja',
    ],
    lastNames: [
      'Solberg', 'Nygaard', 'Lindholm', 'Ekstrom', 'Korhonen', 'Virtanen', 'Bakke', 'Haugen',
      'Engstrom', 'Sorensson', 'Halvorsen', 'Koskinen', 'Maki', 'Aalto', 'Nystrom', 'Lundqvist',
    ],
    codenames: ['FJORD', 'BOREAL', 'VALKYR', 'FROST', 'POLARIS', 'RUNA', 'GLACIER', 'DRIFT'],
  },
  hispanic: {
    firstNames: [
      'Mateo', 'Sebastián', 'Alonso', 'Rodrigo', 'Ignacio', 'Gonzalo', 'Esteban', 'Patricio',
      'Lucía', 'Jimena', 'Paloma', 'Pilar', 'Ximena', 'Candelaria', 'Rocío', 'Marisol',
    ],
    lastNames: [
      'Salazar', 'Montoya', 'Cabrera', 'Ríos', 'Navarro', 'Ibarra', 'Paredes', 'Figueroa',
      'Cordero', 'Valverde', 'Osorio', 'Santana', 'Bermúdez', 'Alarcón', 'Bustos', 'Zamora',
    ],
    codenames: ['CONDOR', 'SIROCO', 'BRÚJULA', 'HALCÓN', 'NIEBLA', 'ACERO', 'CENIT', 'SIGMA'],
  },
  lusophone: {
    firstNames: [
      'Diogo', 'Duarte', 'Gonçalo', 'Vasco', 'Afonso', 'Caio', 'Cauã', 'Murilo',
      'Inês', 'Leonor', 'Mafalda', 'Letícia', 'Camila', 'Clarice', 'Helena', 'Raquel',
    ],
    lastNames: [
      'Almeida', 'Bastos', 'Cardoso', 'Ferreira', 'Monteiro', 'Nogueira', 'Peixoto', 'Queiroz',
      'Ribeiro', 'Sampaio', 'Tavares', 'Vasconcelos', 'Baptista', 'Carvalho', 'Pinheiro', 'Macedo',
    ],
    codenames: ['CARAVELA', 'ATLÂNTICO', 'SERRA', 'ZÊNITE', 'ORLA', 'CORAL', 'BRUMA', 'VENTO'],
  },
  slavic_east: {
    firstNames: [
      'Artem', 'Bogdan', 'Danylo', 'Ilya', 'Kirill', 'Maksym', 'Oleg', 'Taras',
      'Alina', 'Daria', 'Iryna', 'Kateryna', 'Oksana', 'Polina', 'Svetlana', 'Yana',
    ],
    lastNames: [
      'Melnyk', 'Savchenko', 'Morozov', 'Kovalenko', 'Kravchuk', 'Petrov', 'Sidorov', 'Tkachenko',
      'Bondar', 'Orlov', 'Pavlov', 'Rudenko', 'Shevchuk', 'Titov', 'Zaitsev', 'Gorbunov',
    ],
    codenames: ['STEPPA', 'TAIGA', 'BERKUT', 'METEOR', 'GRANIT', 'ZARYA', 'SEVER', 'VEKTOR'],
  },
  europe_central: {
    firstNames: [
      'Bartosz', 'Kacper', 'Marek', 'Ondrej', 'László', 'Mihai', 'Vlad', 'Nikos',
      'Zuzanna', 'Karolina', 'Tereza', 'Klára', 'Eszter', 'Ioana', 'Raluca', 'Eleni',
    ],
    lastNames: [
      'Nowak', 'Kowalczyk', 'Dvorak', 'Prochazka', 'Kovacs', 'Szabo', 'Popescu', 'Ionescu',
      'Papadakis', 'Georgiou', 'Zieliński', 'Varga', 'Stoica', 'Horak', 'Novotny', 'Mazur',
    ],
    codenames: ['DANUBIO', 'CARPAZI', 'BALTICO', 'SCUDO', 'AQUILA', 'PRISMA', 'DELTA', 'TORRE'],
  },
  turkey: {
    firstNames: [
      'Alper', 'Baran', 'Burak', 'Deniz', 'Emre', 'Kaan', 'Mert', 'Serkan',
      'Aslı', 'Cansu', 'Defne', 'Ece', 'Gizem', 'İrem', 'Melis', 'Zeynep',
    ],
    lastNames: [
      'Aksoy', 'Arslan', 'Aydın', 'Çelik', 'Demir', 'Erdoğan-Free', 'Kaya', 'Koç',
      'Öztürk', 'Şahin', 'Yıldız', 'Yılmaz', 'Karahan', 'Tekin', 'Korkmaz', 'Bozkurt',
    ].map((n) => (n === 'Erdoğan-Free' ? 'Sarı' : n)),
    codenames: ['BOSFORO', 'ANATOLIA', 'KARTAL', 'POYRAZ', 'SİPER', 'UFUK', 'GÖLGE', 'YILDIZ'],
  },
  israel: {
    firstNames: [
      'Adi', 'Amit', 'Avi', 'Doron', 'Eitan', 'Gilad', 'Ido', 'Nadav',
      'Dana', 'Hila', 'Lior', 'Maya', 'Noa', 'Roni', 'Shira', 'Tamar',
    ],
    lastNames: [
      'Avrahami', 'Barak-Free', 'Cohen-Free', 'Dagan-Free', 'Mizrahi', 'Peretz', 'Shapira', 'Tal',
      'Ben-Ari', 'Golan', 'Hadad', 'Katz', 'Levy-Free', 'Navon', 'Raz', 'Zohar',
    ].map((n) =>
      n.endsWith('-Free')
        ? ({ 'Barak-Free': 'Alon', 'Cohen-Free': 'Noy', 'Dagan-Free': 'Harari', 'Levy-Free': 'Gefen' }[n] ?? 'Tal')
        : n
    ),
    codenames: ['NEGEV', 'CARMEL', 'ARAVA', 'KESHER', 'ZIKIT', 'OFIRA', 'SAHAR', 'METZADA'],
  },
  arabic_mena: {
    firstNames: [
      'Adel', 'Bassam', 'Fadi', 'Hassan', 'Karim', 'Marwan', 'Nabil', 'Sami',
      'Amina', 'Dina', 'Hala', 'Laila', 'Mona', 'Nadia', 'Rania', 'Salma',
    ],
    lastNames: [
      'Al-Mansour', 'Al-Harbi', 'Al-Zahrani', 'El-Masry', 'El-Sayed', 'Haddad', 'Khoury', 'Nassar',
      'Qasim', 'Rahmani', 'Sabbagh', 'Tawfik', 'Youssef', 'Zayed', 'Bensaid', 'Chouikh',
    ],
    codenames: ['SIMUM', 'OASIS', 'NILOS', 'QASIR', 'MIRAGE', 'SHAMAL', 'CEDRO', 'SAHEL'],
  },
  persian_central: {
    firstNames: [
      'Arman', 'Babak', 'Darius', 'Farid', 'Kaveh', 'Nima', 'Ramin', 'Soroush',
      'Azadeh', 'Darya', 'Laleh', 'Mina', 'Nazanin', 'Parisa', 'Roya', 'Shirin',
    ],
    lastNames: [
      'Ahmadi', 'Bahrami', 'Farhadi', 'Ghasemi', 'Hosseini', 'Jafari', 'Karimi', 'Moradi',
      'Nouri', 'Rostami', 'Sadeghi', 'Taheri', 'Zarei', 'Alimov', 'Bekov', 'Nazarov',
    ],
    codenames: ['ALBORZ', 'PAMIR', 'CASPIO', 'SAMARKAND', 'CYRUS', 'SIMURGH', 'KHORASAN', 'ZAGROS'],
  },
  east_asia: {
    firstNames: [
      'Bo', 'Cheng', 'Haoran', 'Jian', 'Lei', 'Ming', 'Wei', 'Zhiqiang',
      'Bing', 'Fei', 'Jing', 'Lan', 'Lin', 'Mei', 'Qing', 'Yue',
    ],
    lastNames: [
      'Chen', 'Dong', 'Feng', 'Gao', 'He', 'Hu', 'Liang', 'Lin',
      'Luo', 'Ma', 'Song', 'Tang', 'Wu', 'Xie', 'Xu', 'Zhang',
    ],
    codenames: ['GIADA', 'LOTUS', 'DRAGO', 'BAMBOO', 'SHEN', 'ORCHID', 'TIFONE', 'LANTERNA'],
  },
  japan: {
    firstNames: [
      'Daichi', 'Haruto', 'Itsuki', 'Kaito', 'Minato', 'Riku', 'Sora', 'Yuma',
      'Aoi', 'Hina', 'Koharu', 'Mei', 'Rio', 'Sakura', 'Yuna', 'Yuzuki',
    ],
    lastNames: [
      'Aoki', 'Endo', 'Fujimoto', 'Goto', 'Hasegawa', 'Ishikawa', 'Kato', 'Maeda',
      'Miura', 'Murakami', 'Nakagawa', 'Ogawa', 'Okamoto', 'Sakai', 'Sakamoto', 'Yamaguchi',
    ],
    codenames: ['SAKURA', 'TSURU', 'FUJI', 'KAZE', 'HIKARI', 'KIRI', 'SHINOBI', 'AKATSUKI'],
  },
  south_asia: {
    firstNames: [
      'Aarav', 'Aditya', 'Dev', 'Kabir', 'Karan', 'Raghav', 'Varun', 'Zain',
      'Aditi', 'Diya', 'Ishita', 'Kavya', 'Nisha', 'Riya', 'Sana', 'Tara',
    ],
    lastNames: [
      'Agarwal', 'Bansal', 'Chauhan', 'Desai', 'Gill', 'Joshi', 'Kapoor', 'Malik',
      'Mishra', 'Naidu', 'Pandey', 'Rathore', 'Saxena', 'Sharma', 'Sinha', 'Tiwari',
    ],
    codenames: ['MONSONE', 'TIGER', 'INDUS', 'LOTUS', 'GARUDA', 'DECCAN', 'TRISHUL', 'SIACHEN'],
  },
  southeast_asia: {
    firstNames: [
      'An', 'Budi', 'Chai', 'Duc', 'Hendra', 'Minh', 'Putra', 'Somchai',
      'Dewi', 'Hanh', 'Linh', 'Narin', 'Putri', 'Sari', 'Thao', 'Yani',
    ],
    lastNames: [
      'Gunawan', 'Hidayat', 'Kusuma', 'Nguyen', 'Pham', 'Pratama', 'Santoso', 'Setiawan',
      'Srisai', 'Sukarno-Free', 'Tran', 'Vo', 'Wibowo', 'Wijaya', 'Charoen', 'Rattana',
    ].map((n) => (n === 'Sukarno-Free' ? 'Hartono' : n)),
    codenames: ['MEKONG', 'ARCIPELAGO', 'GIUNGLA', 'MONSONE', 'CORALLO', 'GARUDA', 'NAGA', 'STRETTO'],
  },
  africa: {
    firstNames: [
      'Chinedu', 'Emeka', 'Ikenna', 'Kagiso', 'Lekan', 'Siyabonga', 'Thabiso', 'Yusuf',
      'Amara', 'Buhle', 'Chidinma', 'Lerato', 'Nadia', 'Nomvula', 'Sade', 'Zainab',
    ],
    lastNames: [
      'Abubakar', 'Adebayo', 'Afolabi', 'Bello', 'Botha', 'Chukwu', 'Dlamini', 'Eze',
      'Ibrahim', 'Khumalo', 'Mahlangu', 'Mokoena', 'Ngcobo', 'Nwosu', 'Osei', 'Sithole',
    ],
    codenames: ['SAVANA', 'KALAHARI', 'NIGER', 'KAROO', 'ZAMBESI', 'ATLAS', 'LEONE', 'ORIZZONTE'],
  },
};

export const MAJOR_INTELLIGENCE_AGENCIES: Record<string, IntelligenceAgencyBlueprint> = {
  '380': {
    isoNum: '380',
    agencyId: 'agency_380_aise_aisi',
    acronym: 'AISE / AISI',
    fullName: 'Agenzia Informazioni e Sicurezza Esterna / Interna',
    headquarters: 'Roma',
    specialty: 'counterintel',
    cultureKey: 'italy',
    description:
      'Sistema di informazione per la sicurezza della Repubblica italiana: tutela il Mediterraneo allargato, le infrastrutture critiche e il controspionaggio interno.',
  },
  '840': {
    isoNum: '840',
    agencyId: 'agency_840_cia',
    acronym: 'CIA',
    fullName: 'Central Intelligence Agency',
    headquarters: 'Washington D.C.',
    specialty: 'sigint',
    cultureKey: 'anglo',
    description:
      'Principale agenzia di intelligence estera statunitense, dotata di capacità globali SIGINT, satellitari e reti clandestine in ogni teatro strategico.',
  },
  '156': {
    isoNum: '156',
    agencyId: 'agency_156_mss',
    acronym: 'MSS',
    fullName: 'Ministry of State Security (Guoanbu)',
    headquarters: 'Pechino',
    specialty: 'sigint',
    cultureKey: 'east_asia',
    description:
      'Apparato civile di sicurezza e spionaggio estero cinese, focalizzato su cyber-intelligence industriale, controspionaggio e proiezione tecnologica.',
  },
  '276': {
    isoNum: '276',
    agencyId: 'agency_276_bnd',
    acronym: 'BND',
    fullName: 'Bundesnachrichtendienst',
    headquarters: 'Berlino',
    specialty: 'counterintel',
    cultureKey: 'germanic',
    description:
      'Servizio di informazione federale tedesco incaricato del monitoraggio strategico estero, protezione industriale e sicurezza continentale.',
  },
  '250': {
    isoNum: '250',
    agencyId: 'agency_250_dgse',
    acronym: 'DGSE',
    fullName: 'Direction Générale de la Sécurité Extérieure',
    headquarters: 'Parigi',
    specialty: 'humint',
    cultureKey: 'france',
    description:
      'Servizio estero francese noto per le operazioni HUMINT, l’intelligence economica e le reti operative in Europa, Africa e Indo-Pacifico.',
  },
  '826': {
    isoNum: '826',
    agencyId: 'agency_826_mi6',
    acronym: 'MI6 (SIS)',
    fullName: 'Secret Intelligence Service',
    headquarters: 'Londra',
    specialty: 'humint',
    cultureKey: 'anglo',
    description:
      'Storico servizio segreto britannico specializzato nella raccolta di intelligence umana ad alto livello e nell’analisi geopolitica transatlantica.',
  },
  '643': {
    isoNum: '643',
    agencyId: 'agency_643_svr',
    acronym: 'SVR',
    fullName: 'Sluzhba Vneshney Razvedki',
    headquarters: 'Mosca',
    specialty: 'sabotage',
    cultureKey: 'slavic_east',
    description:
      'Servizio di intelligence estera della Federazione Russa orientato a operazioni clandestine, disinformazione e sabotaggio asimmetrico.',
  },
  '804': {
    isoNum: '804',
    agencyId: 'agency_804_hur_sbu',
    acronym: 'HUR / SBU',
    fullName: 'Holovne Upravlinnya Rozvidky / SBU',
    headquarters: 'Kyiv',
    specialty: 'sabotage',
    cultureKey: 'slavic_east',
    description:
      'Direttorato dell’intelligence militare e servizio di sicurezza ucraino, altamente esperti in azioni speciali in profondità e controspionaggio di guerra.',
  },
  '792': {
    isoNum: '792',
    agencyId: 'agency_792_mit',
    acronym: 'MİT',
    fullName: 'Millî İstihbarat Teşkilatı',
    headquarters: 'Ankara',
    specialty: 'humint',
    cultureKey: 'turkey',
    description:
      'Organizzazione nazionale turca con forte penetrazione umana tra Balcani, Caucaso, Medio Oriente e Mediterraneo orientale.',
  },
  '724': {
    isoNum: '724',
    agencyId: 'agency_724_cni',
    acronym: 'CNI',
    fullName: 'Centro Nacional de Inteligencia',
    headquarters: 'Madrid',
    specialty: 'counterintel',
    cultureKey: 'hispanic',
    description:
      'Centro spagnolo per la sicurezza nazionale, attivo nella difesa delle reti critiche, nel Maghreb e nei collegamenti transatlantici.',
  },
  '616': {
    isoNum: '616',
    agencyId: 'agency_616_aw_abw',
    acronym: 'AW / ABW',
    fullName: 'Agencja Wywiadu / Agencja Bezpieczeństwa Wewnętrznego',
    headquarters: 'Varsavia',
    specialty: 'counterintel',
    cultureKey: 'europe_central',
    description:
      'Servizi polacchi di intelligence estera e sicurezza interna in prima linea sul fianco orientale europeo e nella difesa cyber.',
  },
  '528': {
    isoNum: '528',
    agencyId: 'agency_528_aivd',
    acronym: 'AIVD',
    fullName: 'Algemene Inlichtingen- en Veiligheidsdienst',
    headquarters: 'Amsterdam',
    specialty: 'sigint',
    cultureKey: 'germanic',
    description:
      'Servizio olandese d’eccellenza nel controspionaggio cibernetico e nella protezione dei nodi finanziari e tecnologici europei.',
  },
  '056': {
    isoNum: '056',
    agencyId: 'agency_056_vsse',
    acronym: 'VSSE',
    fullName: "Veiligheid van de Staat / Sûreté de l'État",
    headquarters: 'Bruxelles',
    specialty: 'counterintel',
    cultureKey: 'france',
    description:
      'Sicurezza dello Stato belga preposta alla protezione delle istituzioni europee e dei comandi atlantici ospitati a Bruxelles.',
  },
  '752': {
    isoNum: '752',
    agencyId: 'agency_752_must_sapo',
    acronym: 'MUST / SÄPO',
    fullName: 'Militära underrättelse- och säkerhetstjänsten',
    headquarters: 'Stoccolma',
    specialty: 'sigint',
    cultureKey: 'nordic',
    description:
      'Intelligence militare e sicurezza svedese, specializzata nel monitoraggio elettronico del Mar Baltico e dell’Artico.',
  },
  '578': {
    isoNum: '578',
    agencyId: 'agency_578_nis',
    acronym: 'NIS',
    fullName: 'Etterretningstjenesten (Norwegian Intelligence Service)',
    headquarters: 'Oslo',
    specialty: 'sigint',
    cultureKey: 'nordic',
    description:
      'Servizio norvegese dedicato alla sorveglianza artica, marittima e alla difesa delle infrastrutture energetiche offshore.',
  },
  '756': {
    isoNum: '756',
    agencyId: 'agency_756_ndb',
    acronym: 'NDB',
    fullName: 'Nachrichtendienst des Bundes',
    headquarters: 'Berna',
    specialty: 'counterintel',
    cultureKey: 'germanic',
    description:
      'Servizio informativo della Confederazione elvetica, focalizzato su controspionaggio finanziario, proliferazione e neutralità.',
  },
  '040': {
    isoNum: '040',
    agencyId: 'agency_040_dsn',
    acronym: 'DSN',
    fullName: 'Direktion Staatsschutz und Nachrichtendienst',
    headquarters: 'Vienna',
    specialty: 'counterintel',
    cultureKey: 'germanic',
    description:
      'Direzione austriaca per la protezione dello Stato e il controspionaggio al crocevia dell’Europa centrale e balcanica.',
  },
  '300': {
    isoNum: '300',
    agencyId: 'agency_300_eyp',
    acronym: 'EYP',
    fullName: 'Ethniki Ypiresia Pliroforion',
    headquarters: 'Atene',
    specialty: 'humint',
    cultureKey: 'europe_central',
    description:
      'Servizio informativo nazionale greco, concentrato su sicurezza marittima egeica, Balcani meridionali e rotte energetiche.',
  },
  '620': {
    isoNum: '620',
    agencyId: 'agency_620_sied_sis',
    acronym: 'SIED / SIS',
    fullName: 'Serviço de Informações Estratégicas de Defesa',
    headquarters: 'Lisbona',
    specialty: 'counterintel',
    cultureKey: 'lusophone',
    description:
      'Sistema di intelligence portoghese a presidio dei cavi sottomarini atlantici, della cooperazione lusofona e della sicurezza interna.',
  },
  '246': {
    isoNum: '246',
    agencyId: 'agency_246_supo',
    acronym: 'SUPO',
    fullName: 'Suojelupoliisi',
    headquarters: 'Helsinki',
    specialty: 'counterintel',
    cultureKey: 'nordic',
    description:
      'Servizio di sicurezza finlandese specializzato in controspionaggio di frontiera, guerra ibrida e resilienza delle reti critiche.',
  },
  '208': {
    isoNum: '208',
    agencyId: 'agency_208_fe',
    acronym: 'FE',
    fullName: 'Forsvarets Efterretningstjeneste',
    headquarters: 'Copenaghen',
    specialty: 'sigint',
    cultureKey: 'nordic',
    description:
      'Intelligence della difesa danese attiva su SIGINT artica, sicurezza degli stretti baltici e difesa cyber nazionale.',
  },
  '372': {
    isoNum: '372',
    agencyId: 'agency_372_g2',
    acronym: 'G2',
    fullName: 'Directorate of Military Intelligence',
    headquarters: 'Dublino',
    specialty: 'counterintel',
    cultureKey: 'anglo',
    description:
      'Direttorato irlandese per la sicurezza militare, la tutela dei data center europei e la sorveglianza marittima nord-atlantica.',
  },
  '348': {
    isoNum: '348',
    agencyId: 'agency_348_ih',
    acronym: 'IH',
    fullName: 'Információs Hivatal',
    headquarters: 'Budapest',
    specialty: 'humint',
    cultureKey: 'europe_central',
    description:
      'Ufficio ungherese di intelligence civile estera orientato all’analisi balcanica, energetica e centro-europea.',
  },
  '642': {
    isoNum: '642',
    agencyId: 'agency_642_sie_sri',
    acronym: 'SIE / SRI',
    fullName: 'Serviciul de Informații Externe',
    headquarters: 'Bucarest',
    specialty: 'counterintel',
    cultureKey: 'europe_central',
    description:
      'Servizi romeni di informazione esterna e interna con presidio strategico sul Mar Nero e sul fianco sud-orientale.',
  },
  '203': {
    isoNum: '203',
    agencyId: 'agency_203_uzsi_bis',
    acronym: 'ÚZSI / BIS',
    fullName: 'Úřad pro zahraniční styky a informace',
    headquarters: 'Praga',
    specialty: 'counterintel',
    cultureKey: 'europe_central',
    description:
      'Apparato ceco di intelligence estera e controspionaggio noto per l’individuazione di reti clandestine e minacce cibernetiche.',
  },
  '392': {
    isoNum: '392',
    agencyId: 'agency_392_ciro_psia',
    acronym: 'CIRO / PSIA',
    fullName: 'Cabinet Intelligence and Research Office',
    headquarters: 'Tokyo',
    specialty: 'sigint',
    cultureKey: 'japan',
    description:
      'Struttura informativa di Gabinetto del Giappone: coordina raccolta satellitare, analisi navale nel Pacifico e sicurezza pubblica.',
  },
  '410': {
    isoNum: '410',
    agencyId: 'agency_410_nis_kr',
    acronym: 'NIS',
    fullName: 'National Intelligence Service',
    headquarters: 'Seul',
    specialty: 'sigint',
    cultureKey: 'east_asia',
    description:
      'Servizio nazionale sudcoreano di primo piano nella difesa cyber, nella protezione dei semiconduttori e nell’intelligence peninsulare.',
  },
  '356': {
    isoNum: '356',
    agencyId: 'agency_356_raw',
    acronym: 'R&AW',
    fullName: 'Research and Analysis Wing',
    headquarters: 'Nuova Delhi',
    specialty: 'humint',
    cultureKey: 'south_asia',
    description:
      'Ala estera dell’intelligence indiana, focalizzata su Asia meridionale, rotte dell’Oceano Indiano e controterrorismo strategico.',
  },
  '360': {
    isoNum: '360',
    agencyId: 'agency_360_bin',
    acronym: 'BIN',
    fullName: 'Badan Intelijen Negara',
    headquarters: 'Giacarta',
    specialty: 'counterintel',
    cultureKey: 'southeast_asia',
    description:
      'Agenzia statale indonesiana incaricata della sicurezza arcipelagica, del controllo degli stretti e della stabilità interna.',
  },
  '704': {
    isoNum: '704',
    agencyId: 'agency_704_tc2',
    acronym: 'TC2',
    fullName: 'Tổng cục Tình báo Quốc phòng',
    headquarters: 'Hanoi',
    specialty: 'humint',
    cultureKey: 'southeast_asia',
    description:
      'Dipartimento generale dell’intelligence della difesa vietnamita, con radicate capacità umane nel Sud-Est asiatico.',
  },
  '158': {
    isoNum: '158',
    agencyId: 'agency_158_nsb',
    acronym: 'NSB',
    fullName: 'National Security Bureau',
    headquarters: 'Taipei',
    specialty: 'sigint',
    cultureKey: 'east_asia',
    description:
      'Ufficio di sicurezza nazionale di Taiwan: protegge le fonderie strategiche, le reti critiche e il monitoraggio nello Stretto.',
  },
  '764': {
    isoNum: '764',
    agencyId: 'agency_764_nia',
    acronym: 'NIA',
    fullName: 'National Intelligence Agency',
    headquarters: 'Bangkok',
    specialty: 'counterintel',
    cultureKey: 'southeast_asia',
    description:
      'Agenzia nazionale thailandese dedicata alla sicurezza interna, all’analisi del bacino del Mekong e al controspionaggio regionale.',
  },
  '682': {
    isoNum: '682',
    agencyId: 'agency_682_gip',
    acronym: 'GIP',
    fullName: 'General Intelligence Presidency',
    headquarters: 'Riad',
    specialty: 'humint',
    cultureKey: 'arabic_mena',
    description:
      'Presidenza generale dell’intelligence saudita, attiva nella sicurezza del Golfo, delle rotte del Mar Rosso e della stabilità regionale.',
  },
  '784': {
    isoNum: '784',
    agencyId: 'agency_784_sia',
    acronym: 'SIA',
    fullName: 'Signals Intelligence Agency',
    headquarters: 'Abu Dhabi',
    specialty: 'sigint',
    cultureKey: 'arabic_mena',
    description:
      'Agenzia emiratina ad alta tecnologia per la sorveglianza elettronica, la cyber-difesa e la sicurezza marittima dello Stretto di Hormuz.',
  },
  '634': {
    isoNum: '634',
    agencyId: 'agency_634_qss',
    acronym: 'QSS',
    fullName: 'Qatar State Security',
    headquarters: 'Doha',
    specialty: 'humint',
    cultureKey: 'arabic_mena',
    description:
      'Servizio di sicurezza del Qatar con estese reti diplomatiche e informative per la mediazione e la protezione delle esportazioni GNL.',
  },
  '376': {
    isoNum: '376',
    agencyId: 'agency_376_mossad',
    acronym: 'Mossad',
    fullName: "HaMossad leModi'in uleTafkidim Meyuchadim",
    headquarters: 'Tel Aviv',
    specialty: 'sabotage',
    cultureKey: 'israel',
    description:
      'Istituto israeliano per l’intelligence e le operazioni speciali, specializzato in azioni coperte ad alta precisione e contro-proliferazione.',
  },
  '364': {
    isoNum: '364',
    agencyId: 'agency_364_vaja',
    acronym: 'VAJA',
    fullName: "Vezarat-e Ettela'at",
    headquarters: 'Teheran',
    specialty: 'sabotage',
    cultureKey: 'persian_central',
    description:
      'Ministero dell’Intelligence iraniano, imperniato su controspionaggio interno, reti asimmetriche regionali e operazioni cyber.',
  },
  '586': {
    isoNum: '586',
    agencyId: 'agency_586_isi',
    acronym: 'ISI',
    fullName: 'Inter-Services Intelligence',
    headquarters: 'Islamabad',
    specialty: 'humint',
    cultureKey: 'south_asia',
    description:
      'Servizio interforze pakistano con profonda capacità HUMINT in Asia meridionale e lungo i corridoi strategici dell’Asia centrale.',
  },
  '124': {
    isoNum: '124',
    agencyId: 'agency_124_csis',
    acronym: 'CSIS',
    fullName: 'Canadian Security Intelligence Service',
    headquarters: 'Ottawa',
    specialty: 'counterintel',
    cultureKey: 'anglo',
    description:
      'Servizio canadese per la sicurezza delle informazioni, attivo nel controspionaggio tecnologico e nella sorveglianza artica.',
  },
  '484': {
    isoNum: '484',
    agencyId: 'agency_484_cni_mx',
    acronym: 'CNI',
    fullName: 'Centro Nacional de Inteligencia',
    headquarters: 'Città del Messico',
    specialty: 'counterintel',
    cultureKey: 'hispanic',
    description:
      'Centro nazionale messicano focalizzato su sicurezza interna, infrastrutture strategiche e contrasto alle minacce transfrontaliere.',
  },
  '076': {
    isoNum: '076',
    agencyId: 'agency_076_abin',
    acronym: 'ABIN',
    fullName: 'Agência Brasileira de Inteligência',
    headquarters: 'Brasilia',
    specialty: 'counterintel',
    cultureKey: 'lusophone',
    description:
      'Agenzia brasiliana incaricata della sicurezza strategica sudamericana, della tutela amazzonica e della protezione infrastrutturale.',
  },
  '032': {
    isoNum: '032',
    agencyId: 'agency_032_side',
    acronym: 'SIDE',
    fullName: 'Secretaría de Inteligencia de Estado',
    headquarters: 'Buenos Aires',
    specialty: 'humint',
    cultureKey: 'hispanic',
    description:
      'Segreteria di intelligence argentina attiva nel Cono Sur, nel monitoraggio dell’Atlantico meridionale e nella sicurezza economica.',
  },
  '170': {
    isoNum: '170',
    agencyId: 'agency_170_dni',
    acronym: 'DNI',
    fullName: 'Dirección Nacional de Inteligencia',
    headquarters: 'Bogotà',
    specialty: 'humint',
    cultureKey: 'hispanic',
    description:
      'Direzione nazionale colombiana specializzata in intelligence sul campo, sicurezza interna e stabilità dell’area andino-caraibica.',
  },
  '152': {
    isoNum: '152',
    agencyId: 'agency_152_ani',
    acronym: 'ANI',
    fullName: 'Agencia Nacional de Inteligencia',
    headquarters: 'Santiago',
    specialty: 'counterintel',
    cultureKey: 'hispanic',
    description:
      'Agenzia cilena per il coordinamento strategico, la protezione delle risorse minerarie critiche e la sicurezza del Pacifico sudorientale.',
  },
  '036': {
    isoNum: '036',
    agencyId: 'agency_036_asis_asio',
    acronym: 'ASIS / ASIO',
    fullName: 'Australian Secret Intelligence Service',
    headquarters: 'Canberra',
    specialty: 'sigint',
    cultureKey: 'anglo',
    description:
      'Comunità di intelligence australiana impegnata nel monitoraggio dell’Indo-Pacifico, nella difesa cyber e nel controspionaggio.',
  },
  '818': {
    isoNum: '818',
    agencyId: 'agency_818_gis',
    acronym: 'GIS',
    fullName: 'General Intelligence Service (Mukhabarat)',
    headquarters: 'Il Cairo',
    specialty: 'humint',
    cultureKey: 'arabic_mena',
    description:
      'Servizio di intelligence generale egiziano con influenza determinante tra Canale di Suez, Levante, Libia e Corno d’Africa.',
  },
  '710': {
    isoNum: '710',
    agencyId: 'agency_710_ssa',
    acronym: 'SSA',
    fullName: 'State Security Agency',
    headquarters: 'Pretoria',
    specialty: 'counterintel',
    cultureKey: 'africa',
    description:
      'Agenzia sudafricana per la sicurezza dello Stato, la protezione delle risorse minerarie strategiche e il coordinamento africano.',
  },
  '566': {
    isoNum: '566',
    agencyId: 'agency_566_nia_dss',
    acronym: 'NIA / DSS',
    fullName: 'National Intelligence Agency',
    headquarters: 'Abuja',
    specialty: 'counterintel',
    cultureKey: 'africa',
    description:
      'Servizi nigeriani per le operazioni estere in Africa occidentale e la sicurezza delle infrastrutture energetiche del Golfo di Guinea.',
  },
  '012': {
    isoNum: '012',
    agencyId: 'agency_012_dgdse',
    acronym: 'DGDSE',
    fullName: 'Direction Générale de la Documentation et de la Sécurité Extérieure',
    headquarters: 'Algeri',
    specialty: 'humint',
    cultureKey: 'arabic_mena',
    description:
      'Direzione algerina per la sicurezza esterna, attiva su tutto il fronte sahariano-saheliano e sulle rotte energetiche mediterranee.',
  },
  '504': {
    isoNum: '504',
    agencyId: 'agency_504_dged',
    acronym: 'DGED',
    fullName: 'Direction Générale des Études et de la Documentation',
    headquarters: 'Rabat',
    specialty: 'humint',
    cultureKey: 'arabic_mena',
    description:
      'Servizio estero marocchino con forte proiezione informativa tra Africa occidentale, Sahel ed Europa meridionale.',
  },
  '398': {
    isoNum: '398',
    agencyId: 'agency_398_knb',
    acronym: 'KNB',
    fullName: "Komitet Natsional'noy Bezopasnosti",
    headquarters: 'Astana',
    specialty: 'counterintel',
    cultureKey: 'persian_central',
    description:
      'Comitato kazako per la sicurezza nazionale, incaricato dell’equilibrio strategico eurasiatico e della tutela dei corridoi energetici.',
  },
};
