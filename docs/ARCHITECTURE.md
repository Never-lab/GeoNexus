# Architettura — GeoNexus (motore Rust)

GeoNexus è un simulatore geopolitico client-side. Il motore attuale è un'app desktop
Rust a processo singolo basata su **Bevy 0.20.1** (ECS, rendering wgpu, asset) e
**bevy_egui 0.43.2** (egui 0.36) per l'interfaccia. Non c'è un server di gioco: lo
stato vive nel processo e avanza con il clock di simulazione. Il vecchio frontend
React/Electron in `src/` ed `electron/` è congelato come riferimento storico
([LEGACY-TYPESCRIPT.md](LEGACY-TYPESCRIPT.md)).

## Ingresso e plugin

`native/src/main.rs`:

1. carica le impostazioni (`settings::load_settings()`) e decide la modalità finestra
   (`fullscreen` / `borderless` / `windowed`);
2. avvia Bevy con finestra 1600×900 centrata e `MeshPickingPlugin`;
3. registra i plugin: `GlobePlugin`, `CountriesPlugin`, `MapPlugin`, `EconomyPlugin`,
   `OrbitCameraPlugin`, `PickingPlugin`, `SavePlugin`, `ShipsPlugin`, `PlanesPlugin`,
   `RoutesPlugin`, `ViewPlugin`, `SettingsPlugin`, `WarRoomAudioPlugin`,
   `NationUiPlugin`;
4. sul startup applica il tema egui (`theme::apply_theme`).

`NationUiPlugin` (`ui/mod.rs`) è il regista dell'interfaccia e delle azioni: legge lo
stato, disegna la shell con egui e chiama le API pure del motore. La UI è divisa
nei moduli sotto `ui/` (shell, pannelli, tab, inspector, avvio, azioni) con la
stessa API pubblica: `NationUiPlugin`, `UiTab`, gli stati risorsa e gli helper
testati restano raggiungibili da `crate::ui`.

## Mappa dei moduli (`native/src/`)

### Simulazione e stato

| Modulo | Ruolo |
|---|---|
| `main.rs` | Entry point, plugin Bevy, tema iniziale, finestra |
| `game.rs` | `PlayPhase`, `MapView`, `MapMode`, `GameClock` (giorno 0 = 1 gen 2026), `GameSpeed`/`ClockSpeed` (Pausa, 1x, 2x, 4x, 8x), calcolo date civili, `IconTempo` per navi/aerei |
| `economy.rs` | `NationEconomy`, `GlobalMarket`, `ClimateState`, caricamento mondo 2026 embedded, `opening_snapshot`/`opening_nation_for`/`opening_news` (sync Day-0), `advance_world` (tick giornaliero + chiusura mese), `KpiBreakdown`/`LAFFER_PEAKS`, fisco, spesa, energia/impianti, ricerca, IA maggiore, sanzioni, effetto farfalla |
| `blocs.rs` | Allineamento mensile ai blocchi (Occidentale, Orientale, Non allineato) |
| `events.rs` | Crisi/eventi con scelte in sospeso, tempeste solari |
| `laws.rs` | Catalogo leggi, iter parlamentare, negoziazione, voti |
| `politics.rs` | Gruppi sociali, approvazione, scioperi, dinamiche politiche |
| `cabinet.rs` | Ministeri, politici in gabinetto, modificatori, direttive, scandali, missioni bilaterali |
| `mandate.rs` | Mandato di governo e obiettivi |
| `campaign.rs` | Campagna elettorale, carriera, elezioni |
| `politicians.rs`, `politician_pools.rs` | Identità e roster deterministico dei politici |
| `diplomacy.rs` | Trattati, proposte, vertici, Federazione Europea, azioni diplomatiche |
| `foreign.rs` | Azioni verso nazioni estere (guerra, pace, missioni, accordi) |
| `intel.rs` | Agenzie, budget, posture, operazioni, sanzioni attive, relazioni |
| `war.rs` | Fronti, forze, direttive/priorità, briefing, trattati, occupazione/annessione |
| `news.rs` | `NewsDraft` strutturato e `NewsLog` in memoria (max 100 voci) |
| `save.rs` | `NativeSave`, salvataggi multi-slot JSON, validazione, migrazione, reset apertura |

### Geografia, rendering, camera

| Modulo | Ruolo |
|---|---|
| `countries.rs` | `Nation`, caricamento GeoJSON 50m embedded, mesh paesi globo/mappa, palette HOI4, colore controllore, recolor per modo, bordi ribbon, centroidi |
| `map.rs` | Mappa piatta strategica: geometrie, province admin-1, texture terreno, etichette, bordi |
| `globe.rs` | Oceano, atmosfera Fresnel custom (shader WGSL embedded), graticola, stelle |
| `camera.rs` | Camera orbitale/pan/zoom con easing, clamp e input tastiera/mouse |
| `picking.rs` | Hover/selezione nazione, `NationPaint`/`nation_look`, `ShellPointerBlock` per non cliccare dietro i pannelli |
| `view.rs` | Visibilità di globo, mappa, atmosfera e stelle in base a vista/fase/qualità |
| `sea.rs` | Rotte marittime: griglia terra/mare 0.5°, A*, smoothing, cache, stretti |
| `ships.rs`, `planes.rs` | Entità 3D di navi mercantili e aerei lungo le rotte |
| `routes.rs` | Archi linea trade/energia/guerra e marker |
| `icon_mesh.rs` | Sagome prismatiche per navi/aerei |

### UI, media, persistenza

| Modulo | Ruolo |
|---|---|
| `ui/` | Shell egui modulare (nessun file sopra ~2.500 righe): `mod.rs` (stati condivisi, `NationUiPlugin`, shortcut, riesportazioni), `shell.rs` (`draw_nation_panel`, geometria, `ShellState`), `labels.rs`, `tooltip.rs`, `hud.rs`, `ticker.rs`, `drawer.rs`, `rail.rs`, `map_controls.rs`, `widgets.rs`, `crisis.rs`, `start.rs`, `session.rs`, `actions.rs`, `clock.rs`, `tests.rs` (304 test) |
| `ui/inspector/` | Inspector estero: `mod.rs` (helper, `draw_inspector`, trattati/vertici), `negotiator.rs` (Negoziatore Trattati), `diplomacy.rs`, `intel.rs` |
| `ui/tabs/` | Un modulo per tab: `state.rs` (Stato/Overview), `government.rs`, `economy.rs`, `energy.rs`, `politics.rs`, `world.rs`, `war.rs`, `intelligence.rs`, `news.rs` |
| `theme.rs` | Token war-room (colori, raggi, spaziature), `apply_theme`, API bottoni/input/meter |
| `modals.rs` | Modali Pausa, Impostazioni, Salva/Carica, FPS badge; restituiscono esiti puri a `ui/` |
| `overlay.rs` | Stato overlay/modali e scorciatoie da tastiera condivise |
| `icons.rs` | Icone vettoriali egui in griglia 24 (lucide-like) |
| `portraits.rs` | Ritratti reali RGBA embedded + risoluzione stile web |
| `audio.rs` | Sintesi PCM 48 kHz in memoria: colonna sonora war-room 96 s (base + stem tensione con mix per guerra/crisi) e SFX, gestione bus/volume |
| `settings.rs` | Impostazioni persistenti JSON (audio, grafica, display), profili qualità, FPS meter |
| `shaders/atmosphere.wgsl` | Shader WGSL dell'atmosfera Fresnel (embedded) |

## Flusso di simulazione

1. Il clock è `GameClock { day }`; il tempo continuo è in `ClockSpeed` (velocità +
   residuo) e viene avanzato da `ui/clock.rs` in base a `GameSpeed::secs_per_day()`
   (1x 0.85 s, 2x 0.42 s, 4x 0.185 s, 8x 0.075 s per giorno). In pausa il residuo è
   congelato; i passi manuali avanzano di giorni interi.
2. `advance_one_day`/`economy::advance_world` avanza il giorno: sanzioni, guerre,
   shock petrolio, clima, impianti, scioperi, economia giornaliera, intelligence,
   eventi, tempeste solari.
3. A fine mese (giorno multiplo di 30) `settle_month` chiude i conti nazionali,
   applica modificatori (trattati, gabinetto), fa avanzare la ricerca, aggiorna il
   mercato globale, i blocchi, l'IA maggiore, la diplomazia e l'intelligence.
4. Le azioni del giocatore (leggi, diplomazia, gabinetto, guerra, economia, energia,
   intelligence, mandato) passano da `ui/actions.rs` verso le funzioni pubbliche dei moduli;
   gli esiti diventano `NewsDraft`/`NewsLog` e messaggi di UI (`SaveNotice`/toast).
5. Le entità di rendering (`Nation`, `NationPaint`) leggono lo stato economico;
   `countries.rs` ricalcola i colori quando cambia il modo mappa o quando cambiano le
   economie (colore controllore, modo selezionato, selezione/hover).

## Dati e asset

Embedded nel binario (nessuna cartella esterna necessaria a runtime):

- `native/assets/world_2026.json` (~3.1 MB): seed delle 173 nazioni, trattati,
  agenzie, politici, dati economia/clima/energia;
- `native/assets/admin1.json` (~3.1 MB): regioni admin-1 per provincia/hover;
- `native/assets/world_countries.geojson` (~3.9 MB): confini paese 50m;
- `native/assets/portraits_rgba/*.rgba`: 23 ritratti 160×160 RGBA (`include_bytes!`);
- shader `atmosphere.wgsl` (`embedded_asset!`).

Il codice di caricamento usa `include_str!`/`include_bytes!`: non legge più file da
`CARGO_MANIFEST_DIR` a runtime. I file sorgente restano in `native/assets/` per
rigenerazione e test.

## Stato Bevy (risorse e componenti)

- **Risorse**: `GameClock`, `ClockSpeed`, `PlayPhase` (Menu/Running), `MapView`
  (Globe/Map), `MapMode` (6 modi), `GameSettings`, `GlobalMarket`, `ClimateState`,
  `ActiveWars`, `IntelState`, `DiplomacyState`, `CampaignState`, `EventState`,
  `MandateState`, `NewsLog`, `SaveNotice`, `UiOverlayState`, `NationFocus`.
- **Componenti**: `Nation` (ISO, nome, forma, mesh), `NationEconomy` (libro contabile
  e stato politico/economico), `NationPaint` (materiali/mesh), `GlobeSurface`,
  `MapSurface`, `AtmosphereSurface`, `StarsSurface`, entità navi/aerei/rotte.
- Il picking usa `MeshPickingPlugin` più il filtro `ShellPointerBlock`: HUD, dock,
  rail, drawer e ticker non lasciano passare i click alla mappa sottostante.

## Salvataggi e impostazioni

- Formato: `NativeSave` con `day`, mercato, clima, guerre, intelligence, diplomazia,
  campagna, eventi, mandato, `player_iso`, notizie e nazioni; `#[serde(default)]`
  per retrocompatibilità. Validazione su day, ISO, range numerici, duplicati.
- Multi-slot: file JSON nominati con `sanitize_slot`; il vecchio `slot.json` viene
  migrato al primo avvio.
- Percorsi: `save::runtime_base_dir()` = cartella crate in debug
  (`native/saves`, `native/_userdata`), cartella dell'EXE in release
  (`saves/`, `_userdata/` accanto all'eseguibile portable).
- Impostazioni: `native/_userdata/settings.json` in debug, `_userdata/settings.json`
  in release; parse per-campo con default e clamp.

## Test e verifica

- Unit test dentro i moduli Rust (motore, parsing, formule, salvataggi, UI pura,
  geometria, audio synth); si eseguono con `cargo test` in `native/`.
- Nessun test automatico di rendering/UI/hardware: la verifica visiva/uditiva è
  manuale (screenshot in `docs/`).
- Gate CI e comandi in [BUILD.md](BUILD.md); regole di lavoro in
  [CONTRIBUTING.md](CONTRIBUTING.md).
