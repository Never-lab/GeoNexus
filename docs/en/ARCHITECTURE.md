# Architecture — GeoNexus (Rust engine)

[Italiano](../ARCHITECTURE.md) · **English**

GeoNexus is a client-side geopolitical simulator: a single-process Rust desktop app built
on **Bevy 0.20.1** (ECS, wgpu rendering, assets) and **bevy_egui 0.43.2** (egui 0.36) for
the interface. There is no game server: the state lives in the process and advances with
the simulation clock. The old React/Electron frontend was removed and lives on in the git
history ([LEGACY-TYPESCRIPT.md](LEGACY-TYPESCRIPT.md)).

`#NN` references are issues of `andreimariocojocaru/GeoNexus`.

## Entry point and plugins

`native/src/main.rs`:

1. loads the settings (`settings::load_settings()`) and picks the window mode
   (`fullscreen` / `borderless` / `windowed`);
2. registers the `blender` asset source on the `models/` folder next to the EXE
   (`native/models/` in development): `.glb` files found there replace the embedded ones;
3. starts Bevy with a centred 1600×900 window and `MeshPickingPlugin`, then embeds the 20
   `.glb` models from `native/src/assets/models/`;
4. registers the plugins: `WaterPlugin`, `HdriPlugin`, `VolumetricVfxPlugin`,
   `GameStatePlugin`, `GlobePlugin`, `CountriesPlugin`, `MapPlugin`, `EconomyPlugin`, `OrbitCameraPlugin`,
   `PickingPlugin`, `SavePlugin`, `ShipsPlugin`, `PlanesPlugin`, `RoutesPlugin`,
   `World3dPlugin`, `ViewPlugin`, `SettingsPlugin`, `WarRoomAudioPlugin`,
   `NationUiPlugin`;
5. applies the egui theme at startup (`theme::apply_theme`).

`NationUiPlugin` (`ui/mod.rs`) directs the interface and the actions: it reads the state,
draws the shell with egui and calls the engine's pure APIs. The UI is split into the
modules under `ui/`, while `NationUiPlugin`, `UiTab`, the resource states and the tested
helpers stay reachable from `crate::ui`.

## Module map (`native/src/`)

### Simulation and state

| Module | Role |
|---|---|
| `main.rs` | Entry point, Bevy plugins, initial theme, window |
| `game.rs` | `PlayPhase`, `MapView`, `MapMode`, `GameClock` (day 0 = 1 Jan 2026), `GameSpeed`/`ClockSpeed` (hourly clock `00:00`–`23:00` through `advance_clock_hours` at Pause, 0.5x, 1x, 2x, 4x, 8x), civil dates, `IconTempo` for ships and aircraft |
| `economy.rs` | `NationEconomy`, `GlobalMarket`, `ClimateState`, loading of the embedded 2026 world, `opening_snapshot`/`opening_nation_for`/`opening_news` (Day-0 sync), `advance_world` (daily tick, parliamentary process, monthly close), KPI breakdowns (`KpiBreakdown`, `NationKpiBreakdowns`, `compute_nation_breakdowns`), bell-shaped Laffer curve (`LAFFER_PEAKS`/`laffer_rate`, `extreme_tax_growth_drag`, #42), combined tax and spending package (`TaxManeuverDraft`/`confirm_tax_maneuver`), base load versus intermittent balance (`intermittent_grid_penalty`), energy partner reliability (`compute_partner_energy_reliability`, #38), Political Capital recovery (`monthly_political_capital_gain`, #36), selective research (`active_research`, #10), major-power AI with sanction retaliation (#6) |
| `nexus.rs` | Strategic layer: 5 scenarios for 2026 with objectives, National Doctrine tree (5 paths × 3 tiers), AI data centres, 6 strategic straits, leader memory and Red Phone, cyber and drone operations |
| `initiative.rs` | Initiative of the major nations: goal and rival (`Agenda`), memory of facts (`Memory`), step-by-step disputes and ultimatum to the player (#89) |
| `council.rs` | Monthly council (proposals, cost, delayed effect), "Why it changed" comparison, deadlines and final balance of scenario and legislature (#90) |
| `blocs.rs` | `BlocId` (Western, Eastern, Non-aligned) and `review`: monthly realignment from alliances, relations, trade, sanctions and wars |
| `events.rs` | `EventState`/`PendingEvent` with pending choices; dynamic crises and solar storm (`solar_storm_days`, `resolve_choice`) |
| `laws.rs` | Law catalogue, 15–30 day process (`ActiveBill`, `introduce_bill`, `tick_active_bill`), defectors on narrow margins (`apply_franchi_tiratori`), single-party negotiation (`party_negotiation_offers`, `negotiate_party_on_bill`), effect on `coalition_cohesion`, repeal (`repeal_law`, #37), votes (`forecast_votes_with_negotiations`, `VoteFactor`) |
| `politics.rs` | Social groups, approval, strikes, elections, handover to a rival government when the executive falls (`form_caretaker_opposition_government`, #38) |
| `cabinet.rs` | Ministries, politicians in office, modifiers, 4 directives with real trade-offs (#36), foreign intelligence report (`intelligence_report`, #9), scandals |
| `mandate.rs` | Government mandate, 3 live legislature promises (`LegislaturePromise`), playable move to opposition (`acknowledge_with_transition`), debt crisis with 3 choices (`DebtCrisisChoice`/`resolve_debt_crisis`), quarterly report every 90 days (`QuarterlyReport`) (#38) |
| `sim.rs` | The full game day (`advance_day`), used by the clock and by multi-year tests |
| `choices.rs` | Player decisions read back from the state, for promises and objectives |
| `campaign.rs` | Election campaign, career, elections |
| `politicians.rs`, `politician_pools.rs` | Identities and deterministic roster of politicians across 17 cultures (including a dedicated `ROMANIA` pool, #22) |
| `diplomacy.rs` | Treaties and proposals (`evaluate_treaty_acceptance`, `propose_detailed_treaty`, `renew_treaty`, `revoke_treaty`), summits on 6 tracks (`SummitTrack`, `hold_summit`/`hold_summit_roll`), history (`ExchangeRecord`/`exchange_log`), European Federation, diplomatic actions |
| `foreign.rs` | Actions towards foreign nations: alliance with news (#5), war with deterministic entry of co-belligerents (#8), peace, deals, sanctions |
| `intel.rs` | Agencies (`Agency::dossier`), budget, postures, operations, sanctions by instrument (`SanctionInstrument`: trade, finance, energy), AI retaliation queue (`pending_sanction_retaliation`, #6), relations |
| `peace.rs` | After the war: treaty previews, reparations in instalments, resistance and garrisons, integration of annexed land, reactions of other countries, final summary |
| `war.rs` | Fronts (`WarFront.allies` co-belligerents, #8), peacetime defence, forces, directives and priorities, briefing, treaties, occupation and annexation |
| `news.rs` | Structured `NewsDraft`/`NewsItem` and in-memory `NewsLog` (category, severity, title, body, nation; at most 100 entries) |
| `save.rs` | `NativeSave`, multi-slot JSON saves (`SaveFile`/`SaveMeta`/`SAVE_VERSION`), damaged or incompatible file diagnostics (`scan_save_slots`/`SaveSlotDiagnostic`), backup export and import (`export_save_backup`/`import_save_backup`), single-slot migration, opening reset |

### Geography, rendering, camera

| Module | Role |
|---|---|
| `countries.rs` | `Nation`, loading of the embedded 50m GeoJSON, country meshes for globe and map, political palette, controller colour, recolouring by mode, thin ribbon borders, centroids and extent (`NationCentroid`), land index for plant validation (`CountryLandIndex`) |
| `cities.rs` | `WorldCities`: up to 5 main cities for each of the 173 nations (curated for the major ones, capital plus admin-1 anchors for the rest) |
| `map.rs` | Flat strategic map: geometry, admin-1 provinces (`ProvinceIndex`/`find_province_with_index`), terrain texture, thin borders |
| `globe.rs` | Political and Geographic presentations of the globe, embedded Blue Marble texture in the latter, custom Fresnel atmosphere, compact plant markers on land (`resolve_nation_plant_coords`), graticule, stars |
| `camera.rs` | Orbit/pan/zoom camera with easing, opening view on Europe, natural drag, per-nation focus (`nation_focus_target`), full-screen flat map clamped to its edges, automatic 2.5D tilt on zoom (up to about 44°, 53° with the right button), HDR/Bloom post-processing |
| `picking.rs` | Nation hover and selection, `NationPaint`/`nation_look`, `ShellPointerBlock` to avoid clicking through panels |
| `view.rs` | Visibility of globe, map, atmosphere and stars by view, phase and quality |
| `sea.rs` | Sea routes: 0.5° land/sea grid, A*, smoothing, cache, straits |
| `ships.rs`, `planes.rs` | 3D merchant ships and aircraft along the routes |
| `routes.rs` | Trade, energy and war arcs, and markers |
| `rivers.rs` | Rivers and lakes on map and globe by zoom level, and the search for the nearest river used by hydro plants (`nearest_river`) |
| `roads.rs` | Roads and bridges between the player's cities, pylons and cables of the plants |
| `bench.rs` | `--bench` measurement scenes: fixed seed, camera and duration, JSON result |
| `icon_mesh.rs` | Prism silhouettes for ships and aircraft |
| `terrain.rs` | Mountain relief sculpted into the country meshes, ambient occlusion, coastal cliffs, ground height used to seat models |
| `water.rs` | Animated PBR ocean (`OceanWaterMaterial`), shared by map and globe |
| `hdri.rs` | Procedural HDRI sky and lighting kept in sync between map and globe |
| `vfx_smoke.rs` | Volumetric smoke, explosions, trails and mist (`VolumetricSmokeMaterial`) |
| `world3d/mod.rs` | 3D world plugin and `map_size`, the single place for model sizes |
| `world3d/fit.rs` | Measures every `.glb` at startup: brings it to 1 unit, on the ground and centred |
| `world3d/models.rs` | `ModelSlot` (22 slots), embedded models, overrides from `models/`, game states (lights, rotors, smoke) |
| `world3d/infra.rs` | Plants, data centres, cities, port, sea and air traffic |
| `world3d/front.rs` | War fronts: single contour, occupied ground and line on map and globe |
| `world3d/military.rs` | Task forces in the straits, tanks, ships and fighters at the front, missiles |
| `world3d/particles.rs` | Reused trails and puffs: capped pools, no entity spawned and despawned at steady state |
| `world3d/weather.rs` | Seasonal mist and clouds |
| `world3d/sculpt.rs`, `world3d/textures.rs` | Sculpted meshes and procedural PBR textures |

### UI, media, persistence

| Module | Role |
|---|---|
| `ui/` | Modular egui shell, one file per area: `mod.rs` (shared states, `NationUiPlugin`, shortcuts, re-exports), `shell.rs` (`draw_nation_panel`, geometry, `ShellState`), `labels.rs` (country labels with extent and zoom fade, cities, province outline), `plants.rs` (plant icons on map and globe, interactive placement on land, #69), `tooltip.rs`, `hud.rs`, `ticker.rs`, `drawer.rs`, `rail.rs`, `map_controls.rs`, `widgets.rs`, `crisis.rs`, `start.rs`, `session.rs`, `actions.rs`, `clock.rs`, `tests.rs` |
| `ui/inspector/` | Foreign inspector: `mod.rs` (helpers, `draw_inspector`, treaties and summits), `negotiator.rs` (treaty negotiator), `diplomacy.rs`, `intel.rs` |
| `ui/tabs/` | One module per tab: `state.rs`, `government.rs` (with appointment and dossier modals), `economy.rs`, `energy.rs`, `politics.rs`, `world.rs`, `war.rs`, `intelligence.rs`, `news.rs` |
| `flags.rs` | Procedural 3:2 vector flags for all 173 nations (`draw_flag`/`paint_flag`), no external dependency |
| `theme.rs` | War Room tokens (colours, radii, spacing), `apply_theme`, button/input/meter API |
| `artwork.rs` | Embedded illustrations (banners, cards, thumbnails) through `ArtKey` |
| `credits.rs` | Credits tab with authors, sources and licence texts |
| `modals.rs` | Pause, Settings and Save/Load modals, FPS badge; they return plain results to `ui/` |
| `overlay.rs` | Overlay and modal state, shared keyboard shortcuts |
| `icons.rs` | Icon names; the drawings are in `assets/ui/icons.svg` |
| `skin.rs` | Interface textures (`assets/ui/`): panels, buttons, switches, icons |
| `portraits.rs` | Embedded portraits and their resolution by role |
| `audio.rs` | In-memory 48 kHz PCM synthesis: two 96-second music stems (80 BPM), base and tension, mixed with `MusicMixState` and crossfaded on war or crisis, plus effects and `AudioSettings` volumes; no audio files |
| `settings.rs` | `GameSettings` persisted as JSON (`audio`; `graphics`: displayMode, quality, capDpr, reducedAnimations, showFps; `showQuarterlyBriefing`), sanitised per-field parsing, quality profiles, FPS meter |
| `shaders/` | Embedded WGSL shaders: `atmosphere` (Fresnel), `water` (ocean), `smoke` (smoke and mist) |

`GlobePresentation` is a transient resource, separate from `MapMode`: Political is the
default, and Geographic can be selected from the floating dock only in Globe view. The flat
map and the six `MapMode` values are unaffected.

The flat map opens and stays full screen (`map_max_fit_height` and `clamp_map_center` on
the real bounds `[-180, 180] × [y_min, y_max]`): even at minimum zoom there are no empty
margins. On the globe the camera opens on Europe (`47°N, 5°E`) and glides to the selected
nation (`nation_focus_target`).

## Simulation flow

1. The clock is `GameClock { day }`. Continuous time is in `ClockSpeed` (speed, hour
   `00..=23` and sub-hour remainder), advanced by `ui/clock.rs` through
   `advance_clock_hours` using `GameSpeed::secs_per_hour()`:

   | Speed | Seconds per hour | Seconds per day |
   |---|---:|---:|
   | 0.5x | 0.60 | 14.4 |
   | 1x | 0.30 | 7.2 |
   | 2x | 0.15 | 3.6 |
   | 4x | 0.075 | 1.8 |
   | 8x | 0.035 | 0.84 |

   After 24 hours the next day starts. When paused the remainder is frozen, and manual
   steps move by whole days.
2. `advance_one_day`/`economy::advance_world` advances the day: sanctions, wars, oil shock,
   climate, plants, strikes, daily economy, intelligence, events, solar storms.
3. On the last day of the displayed month (`GameClock::is_month_end`) `settle_month` closes the national accounts, applies
   modifiers (treaties, cabinet), advances research and updates the global market, blocs,
   major-power AI, diplomacy and intelligence.
4. Player actions go from `ui/actions.rs` to the modules' public functions; results become
   `NewsDraft`/`NewsLog` entries and UI messages (`SaveNotice`/toast).
5. Rendering entities (`Nation`, `NationPaint`) read the economic state; `countries.rs`
   recomputes colours when the map mode or the economies change.

## State, KPIs, diplomacy and media

- **Day-0 snapshot and KPIs**: `opening_snapshot`/`opening_news`/`opening_treaties` keep
  menu, HUD and reset in line with the first day. `compute_nation_breakdowns` produces
  `NationKpiBreakdowns` (GDP, cash, debt/spread, energy, approval) with `KpiFactor` and
  `KpiTone`; `LAFFER_PEAKS` and `laffer_rate` feed taxes, revenue and the Laffer bar.
  Research has three lines (`research[3]` / `research_done[3]`) with a selectable active
  programme, advanced at month end by `advance_research` (thresholds 100/120/90).
- **Climate and resources**: `advance_climate` updates `ClimateState` (CO2, warming,
  reference emissions); `crop_conditions` derives monthly yield and farm stress.
  `economy.rs` keeps resource balances (`ResourceBalance`) and power plants. The solar
  storm in `events.rs` sets `EventState.solar_storm_days` and `NationEconomy.grid_shock`,
  cutting solar and wind output until the daily counter returns to zero.
- **Sanctions and blocs**: `IntelState::sanction_instruments` stores packages by instrument
  (`Trade`, `Finance`, `Energy`), falling back to all three for old saves;
  `sanction_pressure` feeds `sanction_trade`/`sanction_finance`/`sanction_energy` in
  `NationEconomy`. `blocs::review` reassigns `NationEconomy.bloc` every month.
- **Treaties, summits and history**: `evaluate_treaty_acceptance` computes probability,
  factors and blockers; `propose_detailed_treaty`, `renew_treaty` and `revoke_treaty` apply
  costs and effects and return `TreatyActionResult`. Summits use `SummitTrack::ORDER`/`meta`
  (Heads of Government, Foreign Affairs, Economy, Energy, Defence, Intelligence),
  `summit_official`, `summit_cooldown_remaining` and `hold_summit`/`hold_summit_roll` (the
  roll is injected in tests), and add an `ExchangeRecord` to `DiplomacyState.exchange_log`
  (cap 50, newest first).
- **Structured news**: `NewsDraft` becomes `NewsItem` and is kept in `NewsLog` (at most
  100), with `(day, text)` tuples preserved for saves; legacy entries without a prefix are
  read as `general`/`info`.

## UI, actions and state reading

`WorldResources` (`ui/shell.rs`) holds the resources of the simulated world by name.
`PlayerNation` (`economy.rs`) is the nation in play: only a new game, a load and the return to the
menu change it. The simulation never reads it: it receives the code as its first parameter, or from
`WorldDay::player` in `sim::advance_day`. `NativeSave::apply` checks everything before writing: a
load that fails changes neither the nation nor the world.
`game_blocked_by_window` (`ui/clock.rs`) is the only definition of "a window blocks the game";
`time_blocked` is the same check without the Government dialogs, behind which time keeps running.

`NationUiPlugin` keeps no parallel copy of the simulation: every frame it reads the Bevy
components and resources (`NationEconomy`, `GameClock`, `GameSettings`, `ClimateState`,
`ActiveWars`, `IntelState`, `DiplomacyState`, `CampaignState`, `EventState`,
`MandateState`, `NewsLog`) and calls the modules' pure APIs. The panels are therefore a
view of the same state that `NativeSave` stores.

The in-game shell is made of floating egui areas: a top HUD with 5 clickable KPIs and
breakdown popovers, a rail on the left, the content drawer, the foreign inspector on the
right (with Treaty Negotiator, Summits and History), the map dock with colour modes and
legend, and the news ticker at the bottom. Modals (Pause, Settings, Save/Load, Crisis,
Outcome, Dossier/Appointment) sit on top with a backdrop and pointer block. Visual checks
stay manual.

## Data and assets

Embedded in the binary, so no external folder is needed at runtime:

- `native/assets/world_2026.json` (~3.1 MB): seed of the 173 nations, treaties, agencies,
  politicians, economic, climate and energy data;
- `native/assets/admin1.json` (~3.1 MB): admin-1 regions for provinces and hover;
- `native/assets/world_countries.geojson` (~3.9 MB): 50m country borders;
- `native/assets/rivers_lakes.bin` (~317 KB): 1:10m rivers and lakes, written by
  `native/tools/build_rivers.py`;
- `native/assets/portraits_hd/*.png`: 103 invented 512×512 portraits;
- `native/assets/art_hd/*.png`, `native/assets/art_rgba/*.rgba`: invented illustrations;
- `native/assets/licenses/`: licence texts shown in the Credits tab;
- `native/src/assets/earth/blue_marble_5400x2700_bc7.ktx2`: 13 BC7 mip levels built by
  `native/tools/build_blue_marble_ktx2.py`. The source `world.topo.bathy.200401.3x5400x2700.png`
  stays in the same folder but is not embedded. NASA Blue Marble: Next
  Generation, January 2004, public domain; credit Reto Stöckli / NASA Earth Observatory;
- `native/src/assets/models/*.glb`: 24 3D models (census in
  `native/assets/authoring/README.md`, credits in the folder's `CREDITS.md`);
- the WGSL shaders in `native/src/shaders/`.

The code uses `include_str!`/`include_bytes!` for data and portraits and `embedded_asset!`
for shaders, PNGs, KTX2 and GLBs; it reads no external asset from `CARGO_MANIFEST_DIR` at
runtime. The only, optional, exception is the `models/` folder
([BLENDER-ASSETS-GUIDE.md](BLENDER-ASSETS-GUIDE.md)). Source files stay in the repository
for regeneration and tests; a `.blend` file is authoring source only.

## Bevy state (resources and components)

- **States** (`GameStatePlugin` in `game.rs`): `PlayPhase` (Menu/Running) and `MapView`
  (Globe/Map). Read them with `State<..>` and change them with `NextState<..>`: the switch
  happens at the start of the next frame. Systems needed only during a game use
  `run_if(in_state(PlayPhase::Running))`; `OnExit(PlayPhase::Running)` removes the entities of
  the game and clears the sync keys.
- **Order in `Update`** (`GameSet`): `Sim` (input and game day) → `SyncWorld` (ships, routes,
  fronts and plants follow the simulated world) → `Animate` (movement and effects).
- **Resources**: `GameClock`, `ClockSpeed`, `MapMode` (6 modes), `GameSettings`, `GlobalMarket`, `ClimateState`,
  `ActiveWars`, `IntelState`, `DiplomacyState`, `CampaignState`, `EventState`,
  `MandateState`, `NewsLog`, `SaveNotice`, `UiOverlayState`, `NationFocus`.
- **Components**: `Nation` (ISO code, name, shape, mesh), `NationEconomy` (ledger and
  political/economic state), `NationPaint` (materials and meshes), `GlobeSurface`,
  `MapSurface`, `AtmosphereSurface`, `StarsSurface`, ship/aircraft/route entities.
- Picking uses `MeshPickingPlugin` plus the `ShellPointerBlock` filter: HUD, dock, rail,
  drawer and ticker do not pass clicks to the map underneath.

## Saves and settings

- Format: `NativeSave` with `day`, `hour`, market, climate, wars, intelligence, diplomacy,
  campaign, events, mandate, `player_iso`, news and nations. Fields added later use
  `#[serde(default)]`, so old saves are filled with defaults. Tests in `save.rs` cover
  saves without news, war orders, politician identities or cooldowns, full roster, EU
  history or sanction instruments. Validation covers day, ISO codes, numeric ranges and
  duplicates.
- Multi-slot and backups (#61): `SaveFile` has `version` (`SAVE_VERSION`), `slot`,
  `savedAt`, `meta` and `data`; file names go through `sanitize_slot`; `scan_save_slots`
  sorts valid slots newest first and reports damaged JSON or incompatible versions
  (`SaveSlotDiagnostic`); `export_save_backup` and `import_save_backup` handle backups in
  `saves/backups/`; the old `slot.json` is migrated on first start with a `.bak` copy.
- Paths: `save::runtime_base_dir()` is the crate folder in debug (`native/saves`,
  `native/_userdata`) and the EXE folder in release (`saves/`, `_userdata/`).
- Settings: `native/_userdata/settings.json` in debug, `_userdata/settings.json` in
  release; parsed field by field with defaults and clamping.

## Tests and checks

- Unit tests live inside the Rust modules (engine, parsing, formulas, saves, pure UI,
  geometry, audio synthesis); run them with `cargo test` in `native/`.
- Headless rendering tests (`native/src/render_headless.rs`) check that rendering
  components, nation colours, border meshes and picking are constructible, deterministic
  and finite, without GPU or display. On Windows the same file compiles the three WGSL
  shaders in the real renderer, on the WARP software adapter.
- `bench.rs` (`--bench <scene>`) measures frame times, entities and ticks on fixed scenes.
- There is no automated test of visual rendering, UI or hardware: visual and audio checks
  are manual (screenshots in `docs/`).
- CI gates and commands are in [BUILD.md](BUILD.md); working rules in
  [CONTRIBUTING.md](CONTRIBUTING.md).
