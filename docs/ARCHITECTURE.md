# Architettura

GeoNexus 2026 è un simulatore geopolitico client-side. Non c'è un server di gioco: lo stato vive nel renderer React e avanza di un giorno simulato a ogni tick.

## Ingresso

- Browser: `index.html` carica `src/main.tsx`, che monta `src/App.tsx`.
- Desktop: Electron (`electron/main.cjs`) apre `dist/index.html` dopo `npm run build:web`. In sviluppo si può passare `GEONEXUS_DEV_URL`.
- Il preload (`electron/preload.cjs`) espone solo `window.geoNexusDesktop` per salvataggi e info app. `contextIsolation` è attivo, `nodeIntegration` è spento.

## Strati

| Strato | Ruolo |
| --- | --- |
| `src/App.tsx` | Menu, tick di simulazione, tab, mappa HOI4 o globo 3D, modali |
| `src/components/` | Pannelli, mappa canvas, globo Three.js, schermata iniziale |
| `src/engine/` | Simulazione, politica, diplomazia, costanti, salvataggi |
| `src/data/` | Mondo 2026, leggi, eventi, palette, geografia TopoJSON |
| `electron/` | Finestra desktop, IPC salvataggi, smoke test |

## Flusso di un giorno

1. `App` chiama `advanceSimulationDay` sull'intervallo scelto (1x, 2x, 4x, 8x). Spazio mette in pausa.
2. `simulation.ts` aggiorna economia, energia, filiere, stabilità e crisi.
3. `politics.ts` gestisce leggi, parlamento, gruppi sociali, elezioni e modalità opposizione.
4. `diplomacy.ts` applica le azioni diplomatiche e i conflitti.
5. I pannelli leggono `WorldState` e non tengono una copia parallela del mondo.

## Dati geografici

`src/data/geoLoader.ts` importa `world-atlas`:

- `countries-110m` per la simulazione e il globo, 173 stati sovrani.
- `countries-50m` per la mappa strategica.
- `src/data/admin1.json` per i confini provinciali della mappa strategica, ricavati da Natural Earth 10m admin-1 (pubblico dominio) con `scripts/build-admin1.mjs`.

Vite incorpora questi JSON nel bundle. L'EXE non deve leggere `node_modules` a runtime.

## Salvataggi

- Desktop: JSON in `saves/`, accanto all'app o alla cartella dell'EXE portable.
- Browser: `localStorage`, gestito da `src/engine/storage.ts`.

## Build

Il renderer finisce in `dist/`. `npm run dist:win` impacchetta `dist/`, `electron/` e `package.json` con electron-builder. Dettaglio in [BUILD.md](BUILD.md).
