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

`NationUiPlugin` (`ui.rs`) è il regista dell'interfaccia e delle azioni: legge lo
stato, disegna la shell con egui e chiama le API pure del motore.

## Mappa dei moduli (`native/src/`)

### Simulazione e stato

| Modulo | Ruolo |
|---|---|
| `main.rs` | Entry point, plugin Bevy, tema iniziale, finestra |
| `game.rs` | `PlayPhase`, `MapView`, `MapMode` (sei modi), `GlobePresentation` (Politica default, Geografica opzionale), `GameClock` (giorno 0 = 1 gen 2026), `GameSpeed`/`ClockSpeed` (Pausa, 1x, 2x, 4x, 8x), calcolo date civili, `IconTempo` per navi/aerei |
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
| `globe.rs` | Presentazioni Politica/Geografica del globo, texture Blue Marble embedded in quella geografica, atmosfera Fresnel custom (shader WGSL embedded), graticola, stelle |
| `camera.rs` | Camera orbitale/pan/zoom con easing, clamp e input tastiera/mouse; fit iniziale safe-area della mappa piatta |
| `picking.rs` | Hover/selezione nazione, `NationPaint`/`nation_look`, `ShellPointerBlock` per non cliccare dietro i pannelli |
| `view.rs` | Visibilità di globo, mappa, atmosfera e stelle in base a vista/fase/qualità |
| `sea.rs` | Rotte marittime: griglia terra/mare 0.5°, A*, smoothing, cache, stretti |
| `ships.rs`, `planes.rs` | Entità 3D di navi mercantili e aerei lungo le rotte |
| `routes.rs` | Archi linea trade/energia/guerra e marker |
| `icon_mesh.rs` | Sagome prismatiche per navi/aerei |

### UI, media, persistenza

| Modulo | Ruolo |
|---|---|
| `ui.rs` | Shell egui completa: menu iniziale, HUD, rail, drawer, inspector, ticker, tab, toast, tooltip, modali crisi/esito, collegamento a tutte le azioni; ≈10k righe |
| `theme.rs` | Token war-room (colori, raggi, spaziature), `apply_theme`, API bottoni/input/meter |
| `modals.rs` | Modali Pausa, Impostazioni, Salva/Carica, FPS badge; restituiscono esiti puri a `ui.rs` |
| `overlay.rs` | Stato overlay/modali e scorciatoie da tastiera condivise |
| `icons.rs` | Icone vettoriali egui in griglia 24 (lucide-like) |
| `portraits.rs` | Ritratti reali RGBA embedded + risoluzione stile web |
| `audio.rs` | Sintesi PCM 48 kHz in memoria: colonna sonora war-room 96 s (base + stem tensione con mix per guerra/crisi) e SFX, gestione bus/volume |
| `settings.rs` | Impostazioni persistenti JSON (audio, grafica, display), profili qualità, FPS meter |
| `shaders/atmosphere.wgsl` | Shader WGSL dell'atmosfera Fresnel (embedded) |

`GlobePresentation` è una risorsa transitoria separata da `MapMode`: Politica è il
default e Geografica è selezionabile dal dock flottante solo in vista Globo. La
mappa piatta e i sei valori `MapMode` restano invariati; Blue Marble e fill paese
traslucidi si applicano alla presentazione geografica del globo.

Il primo frame della mappa piatta calcola l'area sicura dai rettangoli logici validi
della shell in `ShellPointerBlock`, inclusi quelli flottanti, e applica il fit una
sola volta con margine del 10% e tetto `MAP_MAX_HEIGHT = 820`. Con drawer e
inspector servono circa 598 unità a 1600×900 e 801 a 1280×720; a 1200×720 ne
servono circa 1033, quindi il tetto può lasciare parte del mondo ritagliata. Non è
un fit garantito per ogni dimensione; dopo il primo framing pan e zoom restano
all'utente.

## Flusso di simulazione

1. Il clock è `GameClock { day }`; il tempo continuo è in `ClockSpeed` (velocità +
   residuo) e viene avanzato da `ui.rs` in base a `GameSpeed::secs_per_day()`
   (1x 0.85 s, 2x 0.42 s, 4x 0.185 s, 8x 0.075 s per giorno). In pausa il residuo è
   congelato; i passi manuali avanzano di giorni interi.
2. `advance_one_day`/`economy::advance_world` avanza il giorno: sanzioni, guerre,
   shock petrolio, clima, impianti, scioperi, economia giornaliera, intelligence,
   eventi, tempeste solari.
3. A fine mese (giorno multiplo di 30) `settle_month` chiude i conti nazionali,
   applica modificatori (trattati, gabinetto), fa avanzare la ricerca, aggiorna il
   mercato globale, i blocchi, l'IA maggiore, la diplomazia e l'intelligence.
4. Le azioni del giocatore (leggi, diplomazia, gabinetto, guerra, economia, energia,
   intelligence, mandato) passano da `ui.rs` verso le funzioni pubbliche dei moduli;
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
- `native/src/assets/earth/world.topo.bathy.200401.3x5400x2700.png`: NASA Blue
  Marble: Next Generation, gennaio 2004, pubblico dominio; attribuzione Reto
  Stöckli / NASA Earth Observatory;
- `native/src/assets/ships/ship_cargo_a.glb`: Kenney Watercraft Kit, CC0 1.0;
  credito facoltativo “Watercraft Kit by Kenney”;
- shader `atmosphere.wgsl` (`embedded_asset!`).

Il codice usa `include_str!`/`include_bytes!` per dati e ritratti, e
`embedded_asset!` per shader, PNG e GLB: non legge asset esterni da
`CARGO_MANIFEST_DIR` a runtime. I file sorgente restano nel repository per
rigenerazione e test. Gli asset visuali elencati sopra sono embedded nel binario;
un eventuale `.blend` è solo sorgente di authoring e non viene caricato a runtime.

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
- Per l'upgrade visuale non sono ancora verificati da Nicholas a schermo/runtime
  l'aspetto della GUI, il passaggio Globo↔Mappa, orientamento/cucitura della
  texture, picking, FPS o memoria.
- Gate CI e comandi in [BUILD.md](BUILD.md); regole di lavoro in
  [CONTRIBUTING.md](CONTRIBUTING.md).
