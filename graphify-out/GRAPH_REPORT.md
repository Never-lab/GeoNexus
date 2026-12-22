# Graph Report - .  (2026-12-22)

## Corpus Check
- 44 files · ~75,196 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 514 nodes · 1176 edges · 17 communities
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 33 edges (avg confidence: 0.89)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- UI shell and panels
- Windows EXE build
- Simulation and politics
- World 2026 data
- HOI4 strategic map
- Globe and geography
- Project documentation
- Electron desktop shell
- Package and allowScripts
- HOI4 map palette
- TypeScript config
- Frontend toolchain
- Diplomacy and layers
- Saves and app runtime

## God Nodes (most connected - your core abstractions)
1. `Nation` - 26 edges
2. `formatBillions()` - 22 edges
3. `WorldState` - 22 edges
4. `App()` - 20 edges
5. `recalculateNationEconomy()` - 17 edges
6. `createMinorNation()` - 16 edges
7. `compilerOptions` - 16 edges
8. `advanceSimulationDay()` - 15 edges
9. `createMajorNation()` - 14 edges
10. `performDiplomaticAction()` - 14 edges

## Surprising Connections (you probably didn't know these)
- `test` --references--> `Vitest suite`  [EXTRACTED]
  package.json → README.md
- `release/` --references--> `output`  [EXTRACTED]
  docs/BUILD.md → package.json
- `Build` --references--> `dist:win`  [EXTRACTED]
  docs/ARCHITECTURE.md → package.json
- `npm run typecheck` --references--> `typecheck`  [EXTRACTED]
  .github/workflows/build-windows.yml → package.json
- `npm test` --references--> `test`  [EXTRACTED]
  .github/workflows/build-windows.yml → package.json

## Import Cycles
- None detected.

## Hyperedges (group relationships)
- **Simulated day flow** — src_app_app, src_engine_simulation_advancesimulationday, src_engine_simulation, src_engine_politics, src_engine_diplomacy, docs_architecture_worldstate [EXTRACTED 1.00]
- **Windows EXE CI pipeline** — github_workflows_build_windows_npm_ci, github_workflows_build_windows_typecheck, github_workflows_build_windows_npm_test, github_workflows_build_windows_dist_win, github_workflows_build_windows_smoke_test, github_workflows_build_windows_geonexus_windows_exe [EXTRACTED 1.00]
- **110m simulation globe and 50m strategic map** — src_data_geoloader, docs_architecture_countries_110m, docs_architecture_countries_50m, src_components_globe3d, src_components_worldmaphoi4 [EXTRACTED 1.00]

## Communities (17 total, 0 thin omitted)

### Community 0 - "UI shell and panels"
Cohesion: 0.07
Nodes (61): DrawerTab, MapViewMode, SPEED_INTERVALS, ToastMessage, CrisisModal(), CrisisModalProps, DiplomacyPanel(), DiplomacyPanelProps (+53 more)

### Community 1 - "Windows EXE build"
Cohesion: 0.05
Nodes (56): Build, dist/, Avvio locale senza CI, Comandi, EXE payload, Cosa entra nell'EXE, CSC_IDENTITY_AUTO_DISCOVERY=false, Unsigned EXEs (+48 more)

### Community 2 - "Simulation and politics"
Cohesion: 0.11
Nodes (50): Butterfly-effect economy, Funzionalità Principali, Modalita Opposizione, Parliament and opposition, Electric grid and power plants, checkDynamicCrisisEvent(), getSimDateParts(), MONTHS_IT (+42 more)

### Community 3 - "World 2026 data"
Cohesion: 0.10
Nodes (44): COUNTRY_CATALOG, CountryCatalogEntry, entry(), iso2ToFlag(), ASEAN_MEMBERS, BILATERAL_OVERRIDES, BRICS_MEMBERS, buildArchetypeParties() (+36 more)

### Community 4 - "HOI4 strategic map"
Cohesion: 0.10
Nodes (35): Globe3DProps, BIOME_PATCHES, BiomePatch, CameraState, CameraTween, createWarHatchPattern(), drawStar(), fbmWrap() (+27 more)

### Community 5 - "Globe and geography"
Cohesion: 0.11
Nodes (33): countries-110m, countries-50m, Dati geografici, 173 sovereign states, AnimatedPulseDot, approxArcDeg(), buildArcCurve(), buildCountryGeometries() (+25 more)

### Community 6 - "Project documentation"
Cohesion: 0.06
Nodes (31): Architettura, React renderer, Client-side simulator, Simulated day tick, Build e CI, Grafo del progetto, graphify-out/graph.html, graphify-out/graph.json (+23 more)

### Community 7 - "Electron desktop shell"
Cohesion: 0.08
Nodes (26): contextIsolation, GEONEXUS_DEV_URL, Ingresso, nodeIntegration off, window.geoNexusDesktop, Inizia Simulazione, --smoke-test, Smoke test (+18 more)

### Community 8 - "Package and allowScripts"
Cohesion: 0.07
Nodes (29): npm 11 allowScripts, allowScripts, electron, esbuild, author, build, appId, asar (+21 more)

### Community 9 - "HOI4 map palette"
Cohesion: 0.11
Nodes (22): DIP_ALLY, DIP_FRIEND, DIP_HOSTILE, DIP_NEUTRAL, DIP_PLAYER, DIP_WAR, ENERGY_STOPS, GDP_STOPS (+14 more)

### Community 10 - "TypeScript config"
Cohesion: 0.09
Nodes (21): DOM, DOM.Iterable, ES2022, src, compilerOptions, allowImportingTsExtensions, isolatedModules, jsx (+13 more)

### Community 11 - "Frontend toolchain"
Cohesion: 0.10
Nodes (21): Vite geography bundle, devDependencies, @types/earcut, @types/react, @types/react-dom, @types/three, @types/topojson-client, typescript (+13 more)

### Community 12 - "Diplomacy and layers"
Cohesion: 0.16
Nodes (19): electron/, Flusso di un giorno, src/components/, src/data/, src/engine/, Strati, WorldState, Alliances UE NATO G7 BRICS+ ASEAN MERCOSUR (+11 more)

### Community 13 - "Saves and app runtime"
Cohesion: 0.21
Nodes (18): Salvataggi, Desktop JSON saves, localStorage, Saves, saves/, App(), MAP_MODES, buildInitialNews() (+10 more)

## Knowledge Gaps
- **126 isolated node(s):** `{ app, BrowserWindow, ipcMain }`, `path`, `fs`, `PROJECT_ROOT`, `USER_DATA_DIR` (+121 more)
  These have ≤1 connection - possible missing edges or undocumented components.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `dependencies` connect `Project documentation` to `Package and allowScripts`?**
  _High betweenness centrality (0.115) - this node is a cross-community bridge._
- **Why does `--smoke-test` connect `Electron desktop shell` to `UI shell and panels`?**
  _High betweenness centrality (0.076) - this node is a cross-community bridge._
- **Why does `devDependencies` connect `Frontend toolchain` to `Package and allowScripts`, `Windows EXE build`?**
  _High betweenness centrality (0.073) - this node is a cross-community bridge._
- **What connects `{ app, BrowserWindow, ipcMain }`, `path`, `fs` to the rest of the system?**
  _126 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `UI shell and panels` be split into smaller, more focused modules?**
  _Cohesion score 0.06993006993006994 - nodes in this community are weakly interconnected._
- **Should `Windows EXE build` be split into smaller, more focused modules?**
  _Cohesion score 0.05202661826981246 - nodes in this community are weakly interconnected._
- **Should `Simulation and politics` be split into smaller, more focused modules?**
  _Cohesion score 0.11380471380471381 - nodes in this community are weakly interconnected._