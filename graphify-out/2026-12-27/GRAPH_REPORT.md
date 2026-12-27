# Graph Report - GeoNexus  (2026-12-24)

## Corpus Check
- 108 files · ~284,030 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 2130 nodes · 5962 edges · 89 communities (88 shown, 1 thin omitted)
- Extraction: 98% EXTRACTED · 2% INFERRED · 0% AMBIGUOUS · INFERRED: 119 edges (avg confidence: 0.79)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `65e7561b`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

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
- CampaignState
- IntelState
- intelligence.ts
- orbit_camera
- economy.rs
- cabinet.rs
- types.ts
- war.ts
- picking.rs
- sync_routes
- DiplomacyState
- NationEconomy
- ActiveWars
- campaign.ts
- campaign.rs
- sync_trade_planes
- cabinet.ts
- sync_trade_ships
- diplomacyAdvanced.ts
- events.rs
- portraitRegistry.ts
- build-admin1.mjs
- DiplomacyPanel.tsx
- politicians.ts
- war.rs
- audio.ts
- GovernmentPanel.tsx
- SettingsModal.tsx
- spawn_map
- act
- provinceLoader.ts
- holdOfficialSummit
- main.cjs
- simulation.test.ts
- theme.rs
- 1. Token esatti
- laws.rs
- PoliticianPortrait.tsx
- countries.rs
- Nation
- dist:win
- geoLoader.ts
- dependencies
- load_countries
- sync_view_visibility
- StartScreen.tsx
- mandate.ts
- files
- scripts
- package.json
- systems.ts
- extract-zip Electron unpack
- windows-exe job
- Audit iniziale — 2026-12-22
- GRAPH.md
- spawn_countries
- PlantKind
- attach_world_economies
- NewsItem
- Backlog GeoNexus — 22 dicembre 2026
- UI nativa — piano a settori (24 dicembre 2026)
- GeoNexus — Spec shell nativa (egui) dai pannelli web
- Funzionalità Principali
- export-world-2026.mjs
- export-world-countries.mjs
- CrisisModal.tsx
- Guerra — stato al 22 dicembre 2026
- CountriesPlugin
- EconomyPlugin
- MapPlugin
- WarRecord
- admin1-json.d.ts

## God Nodes (most connected - your core abstractions)
1. `NationEconomy` - 199 edges
2. `IntelState` - 82 edges
3. `App()` - 64 edges
4. `ActiveWars` - 55 edges
5. `Nation` - 48 edges
6. `CampaignState` - 47 edges
7. `WorldState` - 46 edges
8. `DiplomacyState` - 42 edges
9. `draw_nation_panel()` - 40 edges
10. `advanceSimulationDay()` - 38 edges

## Surprising Connections (you probably didn't know these)
- `test` --references--> `Vitest suite`  [EXTRACTED]
  package.json → README.md
- `release/` --references--> `output`  [EXTRACTED]
  docs/BUILD.md → package.json
- `Windows x64 EXE host` --references--> `build:web`  [EXTRACTED]
  docs/BUILD.md → package.json
- `Build` --references--> `dist:win`  [EXTRACTED]
  docs/ARCHITECTURE.md → package.json
- `Comandi` --references--> `dist:win`  [EXTRACTED]
  docs/BUILD.md → package.json

## Import Cycles
- None detected.

## Hyperedges (group relationships)
- **Simulated day flow** — src_app_app, src_engine_simulation_advancesimulationday, src_engine_simulation, src_engine_politics, src_engine_diplomacy, docs_architecture_worldstate [EXTRACTED 1.00]
- **Windows EXE CI pipeline** — github_workflows_build_windows_npm_ci, github_workflows_build_windows_typecheck, github_workflows_build_windows_npm_test, github_workflows_build_windows_dist_win, github_workflows_build_windows_smoke_test, github_workflows_build_windows_geonexus_windows_exe [EXTRACTED 1.00]
- **110m simulation globe and 50m strategic map** — src_data_geoloader, docs_architecture_countries_110m, docs_architecture_countries_50m, src_components_globe3d, src_components_worldmaphoi4 [EXTRACTED 1.00]

## Communities (89 total, 1 thin omitted)

### Community 0 - "UI shell and panels"
Cohesion: 0.10
Nodes (27): BUDGET_SLIDERS, EconomyPanel, EconomyPanelInner(), EconomyPanelProps, RESOURCE_INPUT_NAMES, TAX_SLIDERS, EnergyPanel, EnergyPanelInner() (+19 more)

### Community 1 - "Windows EXE build"
Cohesion: 0.14
Nodes (17): Avvio locale senza CI, Stale launcher path D:\giochi\geonexus-2026, Build Windows EXE, GeoNexus 2026 document title, dev, dev:web, Avvia GeoNexus 2026.bat, Avvia GeoNexus 2026.vbs (+9 more)

### Community 2 - "Simulation and politics"
Cohesion: 0.18
Nodes (33): checkSolarStorm(), getSimDateParts(), computeTreatyModifiers(), TreatyModifiers, advanceClimate(), advanceSimulationDay(), AggregatedLawEffects, buildCausalLog() (+25 more)

### Community 3 - "World 2026 data"
Cohesion: 0.15
Nodes (35): getHoi4BaseColor(), ASEAN_MEMBERS, BILATERAL_OVERRIDES, BRICS_MEMBERS, buildArchetypeParties(), buildDefaultCausalLog(), buildInitialHistory(), buildInitialNews() (+27 more)

### Community 4 - "HOI4 strategic map"
Cohesion: 0.05
Nodes (48): BIOME_PATCHES, BiomePatch, CachedMapArc, CachedMapPoint, CachedPlantMarker, CameraState, CameraTween, DASH_EMPTY (+40 more)

### Community 5 - "Globe and geography"
Cohesion: 0.07
Nodes (46): AnimatedPulseDot, applyCountryMaterialState(), approxArcDeg(), buildArcCurve(), buildCountryGeometries(), CameraTween, COLOR_ANTARCTICA, COLOR_BLACK (+38 more)

### Community 6 - "Project documentation"
Cohesion: 0.14
Nodes (13): Architettura, countries-110m, React renderer, Client-side simulator, Simulated day tick, Build e CI, react, react (+5 more)

### Community 7 - "Electron desktop shell"
Cohesion: 0.25
Nodes (9): Inizia Simulazione, --smoke-test, Smoke test, win-unpacked/, smoke_result.json, Smoke test unpacked app, release/win-unpacked, #root (+1 more)

### Community 8 - "Package and allowScripts"
Cohesion: 0.12
Nodes (16): build, appId, asar, directories, npmRebuild, nsis, portable, productName (+8 more)

### Community 9 - "HOI4 map palette"
Cohesion: 0.10
Nodes (22): computeNationVisualColorInto(), DIP_ALLY, DIP_FRIEND, DIP_HOSTILE, DIP_NEUTRAL, DIP_PLAYER, DIP_WAR, ENERGY_STOPS (+14 more)

### Community 10 - "TypeScript config"
Cohesion: 0.09
Nodes (21): DOM, DOM.Iterable, ES2022, src, compilerOptions, allowImportingTsExtensions, isolatedModules, jsx (+13 more)

### Community 11 - "Frontend toolchain"
Cohesion: 0.10
Nodes (21): Vite geography bundle, devDependencies, @types/earcut, @types/react, @types/react-dom, @types/three, @types/topojson-client, typescript (+13 more)

### Community 12 - "Diplomacy and layers"
Cohesion: 0.15
Nodes (31): electron/, Flusso di un giorno, src/components/, src/data/, src/engine/, Strati, WorldState, Modalita Opposizione (+23 more)

### Community 13 - "Saves and app runtime"
Cohesion: 0.10
Nodes (38): Salvataggi, Desktop JSON saves, localStorage, Saves, saves/, App(), DrawerTab, MAP_MODES (+30 more)

### Community 17 - "CampaignState"
Cohesion: 0.05
Nodes (95): showing_map(), CampaignState, Default, Option, Self, player_iso(), civil_date(), GameClock (+87 more)

### Community 18 - "IntelState"
Cohesion: 0.07
Nodes (66): active_assignments(), adjust_relations(), advance_day(), Agency, AgencySeed, Agent, AgentSeed, AgentStatus (+58 more)

### Community 19 - "intelligence.ts"
Cohesion: 0.08
Nodes (81): AGENT_STATUS_META, DOSSIER_TIER_STYLE, INCIDENT_OUTCOME_META, IntelligencePanelInner(), IntelligencePanelProps, IntelSubTab, meterColor(), OP_CATEGORY_LABEL (+73 more)

### Community 20 - "orbit_camera"
Cohesion: 0.05
Nodes (68): AccumulatedMouseScroll, MeshMaterial3d, apply_orbit(), apply_zoom(), CameraFocus, clamp_distance(), ease_in_out(), ease_is_monotonic_on_samples() (+60 more)

### Community 21 - "economy.rs"
Cohesion: 0.08
Nodes (54): Item, Iterator, ActiveStrike, advance_climate(), advance_intel(), campaign_drift_and_italy_election_match_typescript(), ClimateState, diplomacy_matches_treaty_drift_and_intel_sharing() (+46 more)

### Community 22 - "cabinet.rs"
Cohesion: 0.09
Nodes (51): apply_modifiers(), appoint(), axis(), CabinetMods, clamp(), deterministic_unit(), diplomacy_bonus(), dismiss() (+43 more)

### Community 23 - "types.ts"
Cohesion: 0.06
Nodes (47): CampaignPanel, CampaignPanelProps, ElectionResultModal(), ElectionResultModalProps, OutcomeModal(), OutcomeModalProps, getDistinctPartyColor(), ParliamentHemicycle() (+39 more)

### Community 24 - "war.ts"
Cohesion: 0.11
Nodes (49): DIRECTIVES, Meter, PRIORITIES, Stat, TERMS, WarCard, WarPanel, WarPanelInner() (+41 more)

### Community 25 - "picking.rs"
Cohesion: 0.09
Nodes (46): Added, attach_nation_picking(), clear_hover_over_ui(), clear_selection_on_ocean_click(), DragDistance, hover_tint(), hover_tint_lightens_and_clamps(), is_click() (+38 more)

### Community 26 - "sync_routes"
Cohesion: 0.08
Nodes (40): Handle, arc_dir(), arc_line_mesh(), arc_point(), arc_point_antipodes_stay_finite_over_the_north_pole(), arc_point_endpoints_are_on_the_surface(), arc_point_lift_grows_with_distance(), arc_point_midpoint_lifts_above_the_surface() (+32 more)

### Community 27 - "DiplomacyState"
Cohesion: 0.11
Nodes (43): clamp(), deterministic_roll(), diplomacy_bonus(), DiplomacyFile, DiplomacyState, hash_deterministic(), hold_summit(), ids() (+35 more)

### Community 28 - "NationEconomy"
Cohesion: 0.06
Nodes (14): ActiveStrike, BlocId, BlocId, choose(), opening_blocs_match_typescript(), pole(), review(), Option (+6 more)

### Community 29 - "ActiveWars"
Cohesion: 0.15
Nodes (30): BTreeMap, advance_world(), build_player_plant(), clamp(), corridor_gw(), crop_conditions(), decommission_player_plant(), GlobalMarket (+22 more)

### Community 30 - "campaign.ts"
Cohesion: 0.16
Nodes (37): CampaignPanelInner(), PLANK_TOP_TARGETS, getHeadOfGovernment(), adjustPartiesAfterPropaganda(), applyElectionToCareerAndCampaign(), callSnapElection(), CAMPAIGN_ACTIONS, CAMPAIGN_PLANKS (+29 more)

### Community 31 - "campaign.rs"
Cohesion: 0.13
Nodes (28): adjust_parties(), call_snap_election(), CampaignAction, CareerRank, clamp(), deterministic_unit(), election_boost(), execute() (+20 more)

### Community 32 - "sync_trade_planes"
Cohesion: 0.11
Nodes (29): antipodal_pose_is_finite_and_nonzero(), arc_dir(), is_long_route(), lat_lon_dir(), long_route_threshold_is_35_degrees(), mid_arc_height_grows_with_the_chord(), move_planes(), plane_pose() (+21 more)

### Community 33 - "cabinet.ts"
Cohesion: 0.23
Nodes (29): buildMinistryRoleTitle(), ensureNationPoliticians(), MINISTRY_ORDER, appointMinister(), buildReserveRoleTitle(), CABINET_DIRECTIVES, clamp(), computeCabinetModifiers() (+21 more)

### Community 34 - "sync_trade_ships"
Cohesion: 0.11
Nodes (28): lat_lon_dir(), move_ships(), App, Assets, Color, Commands, Entity, Mesh (+20 more)

### Community 35 - "diplomacyAdvanced.ts"
Cohesion: 0.12
Nodes (29): OfficialSlotCard(), BASELINE_2026_TREATIES, BaselineTreatySeed, buildOpeningProposal(), computeIdeologyCentroid(), evaluateTreatyAcceptance(), fullName(), generateMonthlyAiProposal() (+21 more)

### Community 36 - "events.rs"
Cohesion: 0.18
Nodes (26): apply_choice(), build_event(), c(), catalog_choice(), Choice, clamp(), dynamic_crisis(), EventState (+18 more)

### Community 37 - "portraitRegistry.ts"
Cohesion: 0.11
Nodes (25): COUNTRY_CATALOG, CountryCatalogEntry, entry(), iso2ToFlag(), buildArchivalFilterCss(), buildEmergencyFallbackPool(), buildRegionalPools(), CURATED_ID_OVERRIDES (+17 more)

### Community 38 - "build-admin1.mjs"
Cohesion: 0.13
Nodes (24): buildPointBridge(), byIso2, cleanOpenRing(), closestPointOnRing(), compactRing(), DISSOLVE_WHOLE_COUNTRY, dissolveRings(), dissolveRingsCore() (+16 more)

### Community 39 - "DiplomacyPanel.tsx"
Cohesion: 0.15
Nodes (24): acceptanceBarClass(), acceptanceColor(), DiplomacyPanelInner(), OUTCOME_STYLE, PROPOSAL_KIND_LABEL, renderTrackIcon(), renderTreatyIcon(), ForeignNationCardInner() (+16 more)

### Community 40 - "politicians.ts"
Cohesion: 0.15
Nodes (25): buildMinistryBio(), buildPortraitSpec(), clamp(), CULTURE_POOLS, CultureKey, CulturePool, deriveIdeologyLabel(), generateNationPoliticians() (+17 more)

### Community 41 - "war.rs"
Cohesion: 0.22
Nodes (23): advance_wars(), ai_commit(), apply_occupation(), attrit(), capital_km(), capitulation(), clamp(), default_forces() (+15 more)

### Community 42 - "audio.ts"
Cohesion: 0.16
Nodes (10): AmbientNodes, applyAudioSettings(), audioEngine, AudioSettings, initAudioEngine(), OfflineWarRoomAudioEngine, playAlert(), playPauseToggle() (+2 more)

### Community 43 - "GovernmentPanel.tsx"
Cohesion: 0.11
Nodes (21): FlagBadge(), FlagBadgeProps, H_BICOLOR, H_TRICOLOR, V_TRICOLOR, ArchiveFilter, deltaTone(), DossierStatRow (+13 more)

### Community 44 - "SettingsModal.tsx"
Cohesion: 0.15
Nodes (21): ControlEntry, DISPLAY_MODE_OPTIONS, DisplayModeOption, kbdStyle, MAP_CONTROLS, QUALITY_OPTIONS, QualityOption, SettingsModal() (+13 more)

### Community 45 - "spawn_map"
Cohesion: 0.16
Nodes (21): flat_mesh(), graticule_color(), graticule_mesh(), graticule_segment_count(), graticule_segments(), italy_has_a_flat_mesh(), Assets, Color (+13 more)

### Community 46 - "act"
Cohesion: 0.21
Nodes (17): act(), ceasefire_refusal(), clamp(), cut_links(), diplomacy_mult(), ForeignAction, index_of(), italy_foreign_actions_match_typescript() (+9 more)

### Community 47 - "provinceLoader.ts"
Cohesion: 0.19
Nodes (17): computeVisualAnchor(), findProvinceAt(), GeoBBox, getCountryProvinceBBoxes(), getProvincesByCountry(), GRID_COLS, GRID_ROWS, hydrateIndex() (+9 more)

### Community 48 - "holdOfficialSummit"
Cohesion: 0.29
Nodes (19): addResearchPoints(), addUnique(), clamp(), computeCorridorGW(), deterministicRoll(), ensureWorldDiplomacy(), hashDeterministic(), holdOfficialSummit() (+11 more)

### Community 49 - "main.cjs"
Cohesion: 0.16
Nodes (15): GEONEXUS_DEV_URL, { app, BrowserWindow, ipcMain, screen }, applyDisplayMode(), createWindow(), DISPLAY_MODE_FILE, fs, getWindowedBounds(), IS_SMOKE_TEST (+7 more)

### Community 50 - "simulation.test.ts"
Cohesion: 0.20
Nodes (14): checkDynamicCrisisEvent(), EVENT_TEMPLATE_CATALOG, pickByRng(), ensureWorldClimate(), ensureWorldSystems(), makeDefaultMarket(), makeEmptyResources(), makeMockNation() (+6 more)

### Community 51 - "theme.rs"
Cohesion: 0.14
Nodes (8): Color32, apply_egui_theme(), EguiContexts, apply_theme(), luminance(), Context, war_room_visuals(), Visuals

### Community 52 - "1. Token esatti"
Cohesion: 0.12
Nodes (15): 1.1 Token condivisi web↔2D/3D — `HOI4_MAP_COLORS`, 1.2 Colori nazioni (political), 1.3 Globo 3D — oceano, graticola, atmosfera, stelle, bordi, 1.4 Mappa 2D — oceano, graticola, rilievi, bande, bordi, 1.5 Etichette 2D (il globo 3D non ha label testuali di paese), 1.6 Modi dati (palette `resolveHoi4NationTint`, non political), 1. Token esatti, 2.1 Globo 3D — Bézier quadratica (+7 more)

### Community 53 - "laws.rs"
Cohesion: 0.25
Nodes (15): catalog(), Category, clamp(), effects(), forecast(), italy_law_votes_match_typescript(), Law, law_vote_bonus() (+7 more)

### Community 54 - "PoliticianPortrait.tsx"
Cohesion: 0.18
Nodes (15): OfficialSlotCardProps, DEFAULT_PORTRAIT, hashSeed(), IRIS_PALETTE, mixHex(), mixRgb(), PainterlyPortraitSvg(), PainterlySvgProps (+7 more)

### Community 55 - "countries.rs"
Cohesion: 0.20
Nodes (13): LineString, assert_hex(), nation_color(), nation_color_featured_hoi4(), nation_color_minor_falls_back_to_hoi4_minor_palette(), NationPaint, north_pole_is_positive_y(), Color (+5 more)

### Community 56 - "Nation"
Cohesion: 0.21
Nodes (13): DiplomacyPanelProps, ForeignNationCardProps, GovernmentPanelProps, OverviewPanelProps, readOnboardingDismissed(), SparklineChart(), SparklineChartProps, EventTemplate (+5 more)

### Community 57 - "dist:win"
Cohesion: 0.19
Nodes (13): Build, dist/, EXE payload, Cosa entra nell'EXE, CSC_IDENTITY_AUTO_DISCOVERY=false, Unsigned EXEs, electron-builder, CSC_IDENTITY_AUTO_DISCOVERY (+5 more)

### Community 58 - "geoLoader.ts"
Cohesion: 0.23
Nodes (12): countries-50m, Dati geografici, computeLargestRingInfo(), computeRingMetrics(), GeoCountryFeature, loadDetailedMapGeography(), loadWorldGeography(), NO_ID_FALLBACK (+4 more)

### Community 59 - "dependencies"
Cohesion: 0.15
Nodes (13): earcut, lucide-react, dependencies, earcut, lucide-react, react-dom, three, topojson-client (+5 more)

### Community 60 - "load_countries"
Cohesion: 0.26
Nodes (13): Feature, Geometry, CountryShape, feature_iso(), geometry_polygons(), load_countries(), Nation, polygon_from_rings() (+5 more)

### Community 61 - "sync_view_visibility"
Cohesion: 0.15
Nodes (11): GlobeSurface, MapSurface, App, Plugin, Query, Res, With, sync_view_visibility() (+3 more)

### Community 62 - "StartScreen.tsx"
Cohesion: 0.26
Nodes (10): PauseMenuModal(), PauseMenuModalProps, StartScreen(), StartScreenProps, playNationSelect(), playUiClick(), CAREER_PORTRAIT_PRESETS, pickDefaultPlanksForParty() (+2 more)

### Community 63 - "mandate.ts"
Cohesion: 0.31
Nodes (12): acknowledgeInstitutionalOutcome(), buildMetricsSnapshot(), clamp(), createInitialMandate(), ensureWorldMandate(), evaluateMandateProgress(), InstitutionalRiskSummary, round1() (+4 more)

### Community 64 - "files"
Cohesion: 0.18
Nodes (9): contextIsolation, Ingresso, nodeIntegration off, window.geoNexusDesktop, { contextBridge, ipcRenderer }, files, dist/**/*, electron/**/* (+1 more)

### Community 65 - "scripts"
Cohesion: 0.25
Nodes (11): Comandi, npm ci, npm test, npm run typecheck, scripts, build:web, export:native-world, start (+3 more)

### Community 66 - "package.json"
Cohesion: 0.20
Nodes (10): npm 11 allowScripts, allowScripts, electron, esbuild, author, description, main, name (+2 more)

### Community 67 - "systems.ts"
Cohesion: 0.29
Nodes (10): blocScore(), capitalDistanceKm(), chooseBloc(), clamp(), instrumentsFrom(), reviewBlocs(), sanctionPressure(), warFrontFactor() (+2 more)

### Community 68 - "extract-zip Electron unpack"
Cohesion: 0.20
Nodes (10): extract-zip Electron unpack, Node.js 22 in CI, Node 26 e extract-zip, Node.js 20+, Requisiti, Windows x64 EXE host, electron, Node.js 22 (+2 more)

### Community 69 - "windows-exe job"
Cohesion: 0.27
Nodes (9): GitHub Actions, portable EXE, release/, NSIS setup EXE, geonexus-windows-exe artifact, GeoNexus-2026 portable EXE, GeoNexus-2026 setup EXE, windows-exe job (+1 more)

### Community 70 - "Audit iniziale — 2026-12-22"
Cohesion: 0.22
Nodes (8): Audit iniziale — 2026-12-22, Blockers per una distribuzione pubblica, Cosa è il progetto, Evidenza controllata, Evidenza mancante, Fix ad alto valore, Prossimo passo, Punti già solidi

### Community 71 - "GRAPH.md"
Cohesion: 0.25
Nodes (8): Grafo del progetto, graphify-out/graph.html, graphify-out/graph.json, graphify-out/GRAPH_REPORT.md, graphify, graphify export html, graphify-out/, graphify update

### Community 72 - "spawn_countries"
Cohesion: 0.25
Nodes (9): country_mesh(), faces_outward(), loads_world_countries_and_builds_italy(), Assets, Commands, Mesh, ResMut, StandardMaterial (+1 more)

### Community 73 - "PlantKind"
Cohesion: 0.28
Nodes (5): plant_blueprint_maintenance(), plant_maintenance(), plant_upkeep(), PlantKind, PlantSeed

### Community 74 - "attach_world_economies"
Cohesion: 0.25
Nodes (8): FreshGlobeNation, attach_world_economies(), review_opening_blocs(), Commands, Entity, Nation, Query, Res

### Community 75 - "NewsItem"
Cohesion: 0.33
Nodes (5): CATEGORY_LABEL_IT, NEWS_FILTERS, NewsPanel, NewsPanelProps, NewsItem

### Community 76 - "Backlog GeoNexus — 22 dicembre 2026"
Cohesion: 0.33
Nodes (5): Backlog GeoNexus — 22 dicembre 2026, Blocco 1 — Funzioni mancanti, Blocco 2 — Test, progetto, codice, Blocco 3 — UI, Ordine consigliato

### Community 77 - "UI nativa — piano a settori (24 dicembre 2026)"
Cohesion: 0.33
Nodes (5): Non in scope, Onda 1 — parallela, file disgiunti (12 subagent), Onda 2 — dopo l'onda 1, sequenziale (lead), Regole per tutti i settori, UI nativa — piano a settori (24 dicembre 2026)

### Community 78 - "GeoNexus — Spec shell nativa (egui) dai pannelli web"
Cohesion: 0.33
Nodes (5): 1. Dimensioni esatte → `egui::Panel`, 2. Bottoni → `Style` egui, 3. Corrispondenza pannello web ↔ native ↔ intervento minimo, 4. Regole layout da NON perdere, GeoNexus — Spec shell nativa (egui) dai pannelli web

### Community 79 - "Funzionalità Principali"
Cohesion: 0.33
Nodes (6): Alliances UE NATO G7 BRICS+ ASEAN MERCOSUR, Global diplomacy and autonomous AI, Butterfly-effect economy, Federazione Europea, Funzionalità Principali, Electric grid and power plants

### Community 80 - "export-world-2026.mjs"
Cohesion: 0.33
Nodes (4): outDir, outFile, plantKinds, root

### Community 81 - "export-world-countries.mjs"
Cohesion: 0.40
Nodes (4): collection, outDir, outFile, root

### Community 82 - "CrisisModal.tsx"
Cohesion: 0.50
Nodes (4): CATEGORY_LABELS, CrisisModal(), CrisisModalProps, CrisisEvent

### Community 83 - "Guerra — stato al 22 dicembre 2026"
Cohesion: 0.50
Nodes (3): Fuori da questo taglio, Guerra — stato al 22 dicembre 2026, In gioco

### Community 84 - "CountriesPlugin"
Cohesion: 0.50
Nodes (3): CountriesPlugin, App, Plugin

### Community 85 - "EconomyPlugin"
Cohesion: 0.50
Nodes (3): EconomyPlugin, App, Plugin

### Community 86 - "MapPlugin"
Cohesion: 0.50
Nodes (3): MapPlugin, App, Plugin

### Community 87 - "WarRecord"
Cohesion: 0.67
Nodes (4): Globe3DProps, WorldMapHOI4Props, MapMode, WarRecord

## Knowledge Gaps
- **298 isolated node(s):** `{ app, BrowserWindow, ipcMain, screen }`, `path`, `fs`, `PROJECT_ROOT`, `USER_DATA_DIR` (+293 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **1 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `NationEconomy` connect `NationEconomy` to `sync_trade_planes`, `sync_trade_ships`, `events.rs`, `war.rs`, `attach_world_economies`, `act`, `CampaignState`, `IntelState`, `orbit_camera`, `economy.rs`, `cabinet.rs`, `laws.rs`, `sync_routes`, `DiplomacyState`, `ActiveWars`, `campaign.rs`?**
  _High betweenness centrality (0.103) - this node is a cross-community bridge._
- **Why does `orbit_camera()` connect `orbit_camera` to `CampaignState`, `NationEconomy`, `picking.rs`?**
  _High betweenness centrality (0.023) - this node is a cross-community bridge._
- **Why does `Nation` connect `Nation` to `UI shell and panels`, `Simulation and politics`, `World 2026 data`, `HOI4 strategic map`, `Globe and geography`, `HOI4 map palette`, `Diplomacy and layers`, `intelligence.ts`, `types.ts`, `war.ts`, `campaign.ts`, `cabinet.ts`, `diplomacyAdvanced.ts`, `DiplomacyPanel.tsx`, `politicians.ts`, `GovernmentPanel.tsx`, `simulation.test.ts`, `PoliticianPortrait.tsx`, `StartScreen.tsx`, `mandate.ts`, `systems.ts`, `WarRecord`?**
  _High betweenness centrality (0.020) - this node is a cross-community bridge._
- **What connects `{ app, BrowserWindow, ipcMain, screen }`, `path`, `fs` to the rest of the system?**
  _298 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `UI shell and panels` be split into smaller, more focused modules?**
  _Cohesion score 0.10114942528735632 - nodes in this community are weakly interconnected._
- **Should `Windows EXE build` be split into smaller, more focused modules?**
  _Cohesion score 0.13725490196078433 - nodes in this community are weakly interconnected._
- **Should `World 2026 data` be split into smaller, more focused modules?**
  _Cohesion score 0.14761904761904762 - nodes in this community are weakly interconnected._