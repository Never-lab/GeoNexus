import { PlantType, ResourceId, SocialGroupId } from './types';

export interface ResourceMeta {
  id: ResourceId;
  name: string;
  unit: string;
  color: string;
  inputs: Partial<Record<ResourceId, number>>;
  description: string;
}

export const RESOURCE_META: Record<ResourceId, ResourceMeta> = {
  energy: {
    id: 'energy',
    name: 'Energia Elettrica',
    unit: 'GW',
    color: '#fbbf24',
    inputs: { oilGas: 0.35 },
    description: 'Alimenta industrie, case, trasporti e data center. Un deficit blocca l’intera economia.',
  },
  oilGas: {
    id: 'oilGas',
    name: 'Gas & Petrolio',
    unit: 'Mtoe',
    color: '#f97316',
    inputs: {},
    description: 'Idrocarburi per centrali termoelettriche, riscaldamento e logistica pesante.',
  },
  minerals: {
    id: 'minerals',
    name: 'Minerali & Acciaio',
    unit: 'Mt',
    color: '#94a3b8',
    inputs: { energy: 0.25 },
    description: 'Materie prime critiche, terre rare, acciaio e rame per industria ed edilizia.',
  },
  agriculture: {
    id: 'agriculture',
    name: 'Agricoltura & Alimentari',
    unit: 'Mt',
    color: '#4ade80',
    inputs: { energy: 0.12, oilGas: 0.12 },
    description: 'Sicurezza alimentare e filiera agroindustriale; impatta direttamente l’inflazione.',
  },
  manufacturing: {
    id: 'manufacturing',
    name: 'Manifattura & Industria',
    unit: 'Idx',
    color: '#38bdf8',
    inputs: { energy: 0.35, minerals: 0.35 },
    description: 'Automobili, macchinari, chimica e beni strumentali. Motore dell’occupazione.',
  },
  tech: {
    id: 'tech',
    name: 'Alta Tecnologia & Chip',
    unit: 'Idx',
    color: '#a78bfa',
    inputs: { energy: 0.3, minerals: 0.25, manufacturing: 0.2 },
    description: 'Semiconduttori, AI, software e telecomunicazioni. Moltiplica la crescita del PIL.',
  },
  services: {
    id: 'services',
    name: 'Servizi & Finanza',
    unit: 'Idx',
    color: '#2dd4bf',
    inputs: { energy: 0.15, tech: 0.2 },
    description: 'Banche, turismo, logistica, commercio e sanità privata.',
  },
  defense: {
    id: 'defense',
    name: 'Difesa & Aerospazio',
    unit: 'Idx',
    color: '#f43f5e',
    inputs: { minerals: 0.3, manufacturing: 0.3, tech: 0.25 },
    description: 'Sistemi militari, difesa aerea, droni e industria aerospaziale.',
  },
};

export const RESOURCE_ORDER: ResourceId[] = [
  'energy',
  'oilGas',
  'minerals',
  'agriculture',
  'manufacturing',
  'tech',
  'services',
  'defense',
];

export interface PlantBlueprint {
  type: PlantType;
  name: string;
  capacityGW: number;
  costB: number;
  buildDays: number;
  maintenanceMonthlyB: number;
  co2PerGW: number;
  color: string;
  needsFuel: boolean;
  description: string;
}

export const PLANT_BLUEPRINTS: Record<PlantType, PlantBlueprint> = {
  nuclear: {
    type: 'nuclear',
    name: 'Centrale Nucleare SMR / Gen-IV',
    capacityGW: 3.2,
    costB: 11.5,
    buildDays: 420,
    maintenanceMonthlyB: 0.16,
    co2PerGW: 0.1,
    color: '#38bdf8',
    needsFuel: false,
    description: 'Altissima potenza stabile 24/7, zero emissioni, costo iniziale e tempi elevati.',
  },
  gas: {
    type: 'gas',
    name: 'Centrale a Ciclo Combinato (Gas)',
    capacityGW: 1.8,
    costB: 2.8,
    buildDays: 140,
    maintenanceMonthlyB: 0.22,
    co2PerGW: 3.4,
    color: '#fb923c',
    needsFuel: true,
    description: 'Costruzione rapida ed erogazione flessibile, ma esposta al prezzo del gas.',
  },
  solar: {
    type: 'solar',
    name: 'Parco Fotovoltaico + Batterie',
    capacityGW: 1.2,
    costB: 2.2,
    buildDays: 90,
    maintenanceMonthlyB: 0.05,
    co2PerGW: 0.15,
    color: '#facc15',
    needsFuel: false,
    description: 'Veloce da installare, bassi costi operativi e apprezzata dagli ambientalisti.',
  },
  wind: {
    type: 'wind',
    name: 'Parco Eolico Offshore',
    capacityGW: 1.6,
    costB: 3.4,
    buildDays: 150,
    maintenanceMonthlyB: 0.07,
    co2PerGW: 0.12,
    color: '#34d399',
    needsFuel: false,
    description: 'Ottima capacità rinnovabile costante in mare aperto, zero carburante.',
  },
  hydro: {
    type: 'hydro',
    name: 'Impianto Idroelettrico & Pompaggio',
    capacityGW: 2.0,
    costB: 5.5,
    buildDays: 240,
    maintenanceMonthlyB: 0.06,
    co2PerGW: 0.08,
    color: '#60a5fa',
    needsFuel: false,
    description: 'Energia pulita modulabile che stabilizza la rete elettrica nazionale.',
  },
  coal: {
    type: 'coal',
    name: 'Centrale Termoelettrica a Carbone',
    capacityGW: 2.2,
    costB: 2.0,
    buildDays: 120,
    maintenanceMonthlyB: 0.2,
    co2PerGW: 7.8,
    color: '#94a3b8',
    needsFuel: true,
    description: 'Economica e potente, ma molto inquinante e osteggiata da giovani e ambientalisti.',
  },
};

export const SOCIAL_GROUP_META: Record<
  SocialGroupId,
  { name: string; priorityLabel: string; color: string }
> = {
  workers: {
    name: 'Operai & Sindacati',
    priorityLabel: 'Occupazione, salari, prezzi energia',
    color: '#f97316',
  },
  middleClass: {
    name: 'Ceto Medio & Famiglie',
    priorityLabel: 'IRPEF, IVA, inflazione, sanità',
    color: '#38bdf8',
  },
  business: {
    name: 'Imprenditori & Finanza',
    priorityLabel: 'Tasse imprese, energia stabile, spread basso',
    color: '#eab308',
  },
  retirees: {
    name: 'Pensionati',
    priorityLabel: 'Welfare, pensioni, sanità pubblica',
    color: '#a78bfa',
  },
  youth: {
    name: 'Giovani & Studenti',
    priorityLabel: 'Istruzione, lavoro, transizione verde',
    color: '#2dd4bf',
  },
  farmers: {
    name: 'Agricoltori',
    priorityLabel: 'Dazi mirati, carburanti, filiera alimentare',
    color: '#84cc16',
  },
  greens: {
    name: 'Ambientalisti',
    priorityLabel: 'Rinnovabili, tagli CO2, ricerca verde',
    color: '#10b981',
  },
};

export const MONTHS_IT = [
  'Gen',
  'Feb',
  'Mar',
  'Apr',
  'Mag',
  'Giu',
  'Lug',
  'Ago',
  'Set',
  'Ott',
  'Nov',
  'Dic',
];

export function formatSimDate(day: number): string {
  const base = new Date(Date.UTC(2026, 0, 1 + day));
  const d = String(base.getUTCDate()).padStart(2, '0');
  const m = MONTHS_IT[base.getUTCMonth()];
  const y = base.getUTCFullYear();
  return `${d} ${m} ${y}`;
}

export function getSimDateParts(day: number): { year: number; month: number; date: number } {
  const base = new Date(Date.UTC(2026, 0, 1 + day));
  return {
    year: base.getUTCFullYear(),
    month: base.getUTCMonth(), // 0..11
    date: base.getUTCDate(), // 1..31
  };
}

export function formatBillions(val: number): string {
  const abs = Math.abs(val);
  const sign = val < 0 ? '-' : '';
  if (abs >= 1000) {
    return `${sign}$${(abs / 1000).toFixed(2)}T`;
  }
  if (abs >= 10) {
    return `${sign}$${abs.toFixed(1)}B`;
  }
  return `${sign}$${abs.toFixed(2)}B`;
}

export function formatSignedBillions(val: number): string {
  const prefix = val > 0 ? '+' : '';
  return `${prefix}${formatBillions(val)}`;
}
