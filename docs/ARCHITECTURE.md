# Architettura — GeoNexus (motore Rust)

**Italiano** · [English](en/ARCHITECTURE.md)

GeoNexus è un simulatore geopolitico client-side. Il motore attuale è un'app desktop
Rust a processo singolo basata su **Bevy 0.20.1** (ECS, rendering wgpu, asset) e
**bevy_egui 0.43.2** (egui 0.36) per l'interfaccia. Non c'è un server di gioco: lo
stato vive nel processo e avanza con il clock di simulazione. Il vecchio frontend
React/Electron è stato rimosso e resta nella storia git
([LEGACY-TYPESCRIPT.md](LEGACY-TYPESCRIPT.md)).

## Ingresso e plugin

`native/src/main.rs`:

1. carica le impostazioni (`settings::load_settings()`) e decide la modalità finestra
   (`fullscreen` / `borderless` / `windowed`);
2. registra la sorgente asset `blender` sulla cartella `models/` accanto all'EXE (in
   sviluppo `native/models/`): i `.glb` presenti lì sostituiscono quelli embedded;
3. avvia Bevy con finestra 1600×900 centrata e `MeshPickingPlugin`, poi incorpora i 20
   modelli `.glb` di `native/src/assets/models/`;
4. registra i plugin: `WaterPlugin`, `HdriPlugin`, `VolumetricVfxPlugin`,
   `GameStatePlugin`, `GlobePlugin`, `CountriesPlugin`, `MapPlugin`, `EconomyPlugin`,
   `OrbitCameraPlugin`, `PickingPlugin`, `SavePlugin`, `ShipsPlugin`, `PlanesPlugin`,
   `RoutesPlugin`, `World3dPlugin`, `ViewPlugin`, `SettingsPlugin`,
   `WarRoomAudioPlugin`, `NationUiPlugin`;
5. sul startup applica il tema egui (`theme::apply_theme`).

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
| `game.rs` | `PlayPhase`, `MapView`, `MapMode`, `GameClock` (giorno 0 = 1 gen 2026), `GameSpeed`/`ClockSpeed` (orologio orario `00:00`–`23:00` via `advance_clock_hours` su Pausa, 0.5x, 1x, 2x, 4x, 8x), calcolo date civili, `IconTempo` per navi/aerei |
| `economy.rs` | `NationEconomy` (`coalition_cohesion`, `active_bill`, `active_research`), `GlobalMarket`, `ClimateState`, caricamento mondo 2026 embedded, `opening_snapshot`/`opening_nation_for`/`opening_news` (sync Day-0), `advance_world` (tick giornaliero + iter parlamentare + chiusura mese), `KpiBreakdown`/`NationKpiBreakdowns`/`compute_nation_breakdowns`, curva di Laffer a campana (`LAFFER_PEAKS`/`laffer_rate` + `extreme_tax_growth_drag`, #42), manovra unificata tasse+spesa (`TaxManeuverDraft`/`confirm_tax_maneuver`), bilanciamento carico base/intermittenti (`intermittent_grid_penalty`) e affidabilità reale partner energetici (`compute_partner_energy_reliability`, #38), ricerca selettiva (`active_research`, #10), IA maggiore con rappresaglia sanzioni (#6), effetto farfalla (Capitale Politico rimosso in `#266`–`#276`, vedi `docs/adr/ADR-rimozione-capitale-politico.md`) |
| `nexus.rs` | Livello strategico: 5 scenari 2026 con obiettivi, albero Dottrina Nazionale (5 percorsi × 3 livelli), Super-Data Center AI, 6 stretti strategici, memoria dei leader e Telefono Rosso, operazioni cyber e droni |
| `initiative.rs` | Iniziativa delle nazioni maggiori: obiettivo e rivale (`Agenda`), memoria dei fatti (`Memory`), dispute a gradini e ultimatum al giocatore (#89) |
| `council.rs` | Consiglio mensile (proposte, costo, effetto ritardato), confronto «Perché è cambiato», scadenze e bilancio finale di scenario e legislatura (#90) |
| `blocs.rs` | `BlocId` (Occidentale, Orientale, Non allineato) e `review`: riallineamento geopolitico mensile da alleanze, relazioni, commercio, sanzioni e guerre |
| `events.rs` | `EventState`/`PendingEvent` con scelte in sospeso; crisi dinamiche e tempesta solare (`solar_storm_days`, `resolve_choice`) |
| `laws.rs` | Catalogo leggi, iter parlamentare 15–30 gg (`ActiveBill`, `introduce_bill`, `tick_active_bill`), franchi tiratori su margini stretti (`apply_franchi_tiratori`), negoziazione singoli partiti (`party_negotiation_offers`, `negotiate_party_on_bill`), impatto su `coalition_cohesion`, abrogazione (`repeal_law`) (#37), voti (`forecast_votes_with_negotiations`, `VoteFactor`) |
| `politics.rs` | Gruppi sociali, approvazione, scioperi, elezioni, transizione a governo rivale su caduta esecutivo (`form_caretaker_opposition_government`, #38) |
| `cabinet.rs` | Ministeri, politici in gabinetto, modificatori, 4 direttive con trade-off reali (#36), Rapporto Intelligence estero (`intelligence_report`, #9), scandali |
| `mandate.rs` | Mandato di governo, 3 Promesse di Legislatura live (`LegislaturePromise`), transizione giocabile all'Opposizione (`acknowledge_with_transition`), Crisi del Debito a 3 scelte (`DebtCrisisChoice`/`resolve_debt_crisis`), Rapporto Trimestrale ogni 90 gg (`QuarterlyReport`) (#38) |
| `sim.rs` | Giorno di gioco completo (`advance_day`), usato dall'orologio e dai test su più anni |
| `choices.rs` | Scelte del giocatore ricavate dallo stato, per promesse e obiettivi |
| `campaign.rs` | Campagna elettorale, carriera, elezioni |
| `politicians.rs`, `politician_pools.rs` | Identità e roster deterministico dei politici su 17 culture (incluso pool `ROMANIA` dedicato, #22) |
| `diplomacy.rs` | Trattati e proposte, negoziazione (`evaluate_treaty_acceptance`, `propose_detailed_treaty`, `renew_treaty`, `revoke_treaty`), vertici a 6 track (`SummitTrack`, `hold_summit`/`hold_summit_roll`), storico (`ExchangeRecord`/`exchange_log`), Federazione Europea, azioni diplomatiche |
| `foreign.rs` | Azioni verso nazioni estere (alleanza con news #5, guerra con ingresso deterministico co-belligeranti #8, pace, accordi, sanzioni) |
| `intel.rs` | Agenzie (`Agency::dossier`), budget, posture, operazioni, sanzioni a strumenti (`SanctionInstrument`: commercio, finanza, energia) e coda rappresaglia IA (`pending_sanction_retaliation`, #6), relazioni |
| `peace.rs` | Dopoguerra: anteprima dei trattati, riparazioni a rate, resistenza e presìdi, integrazione dei territori annessi, reazioni degli altri Paesi, bilancio finale |
| `war.rs` | Fronti (`WarFront.allies` co-belligeranti #8), difesa in pace, forze, direttive/priorità, briefing, trattati, occupazione/annessione |
| `news.rs` | `NewsDraft`/`NewsItem` strutturati e `NewsLog` in memoria (categoria, gravità, titolo, corpo, nazione; max 100 voci) |
| `save.rs` | `NativeSave`, salvataggi multi-slot JSON (`SaveFile`/`SaveMeta`/`SAVE_VERSION`), diagnostica file danneggiati/incompatibili (`scan_save_slots`/`SaveSlotDiagnostic`), export/import backup (`export_save_backup`/`import_save_backup`), migrazione single-slot, reset apertura |

### Geografia, rendering, camera

| Modulo | Ruolo |
|---|---|
| `countries.rs` | `Nation`, caricamento GeoJSON 50m embedded, mesh paesi globo/mappa, palette cartografica calda, colore controllore, recolor per modo, bordi ribbon sottili, centroidi/estensione (`NationCentroid`) e indice terraferma per validazione impianti (`CountryLandIndex`) |
| `cities.rs` | `WorldCities`: massimo 5 capoluoghi/città principali per ciascuna delle 173 nazioni (curati per le maggiori + capitale e ancore admin-1 per le altre) |
| `map.rs` | Mappa piatta strategica: geometrie, province admin-1 (`ProvinceIndex`/`find_province_with_index`), texture terreno, bordi sottili |
| `globe.rs` | Presentazioni Politica/Geografica del globo, texture Blue Marble embedded in quella geografica, atmosfera Fresnel custom (shader WGSL embedded), marker centrali compatti su terraferma (`resolve_nation_plant_coords`), graticola, stelle |
| `camera.rs` | Camera orbitale/pan/zoom con easing, apertura iniziale sull'Europa, drag naturale non invertito, focus mirato per nazione (`nation_focus_target`), mappa piatta full-screen vincolata ai bordi, inclinazione 2.5D automatica allo zoom (fino a circa 44°, 53° con il tasto destro), post-processing HDR/Bloom |
| `picking.rs` | Hover/selezione nazione, `NationPaint`/`nation_look`, `ShellPointerBlock` per non cliccare dietro i pannelli |
| `view.rs` | Visibilità di globo, mappa, atmosfera e stelle in base a vista/fase/qualità |
| `sea.rs` | Rotte marittime: griglia terra/mare 0.5°, A*, smoothing, cache, stretti |
| `ships.rs`, `planes.rs` | Entità 3D di navi mercantili e aerei lungo le rotte |
| `routes.rs` | Elenco unico delle rotte per mappa e globo, linee commercio/energia/guerra |
| `rivers.rs` | Fiumi e laghi su mappa e globo per livelli di zoom, e ricerca del fiume più vicino per le centrali idroelettriche (`nearest_river`) |
| `roads.rs` | Strade e ponti fra le città del giocatore, tralicci e cavi delle centrali |
| `bench.rs` | Scene di misura `--bench`: seme, camera e durata fissi, risultato in JSON |
| `terrain.rs` | Rilievi montuosi scolpiti nelle mesh dei paesi, occlusione ambientale, scogliere costiere, altezza del terreno per appoggiare i modelli |
| `water.rs` | Oceano PBR animato (`OceanWaterMaterial`), condiviso da mappa e globo |
| `hdri.rs` | Cielo HDRI procedurale e luce sincronizzata tra mappa e globo |
| `vfx_smoke.rs` | Fumo, esplosioni, scie e nebbia volumetrici (`VolumetricSmokeMaterial`) |
| `world3d/mod.rs` | Plugin del mondo 3D e `map_size`, unico punto per le dimensioni dei modelli |
| `world3d/fit.rs` | Misura di ogni `.glb` all'avvio: lo porta a 1 unità, a terra e centrato |
| `world3d/models.rs` | `ModelSlot` (22 slot), modelli embedded, override da `models/`, stati di gioco (luci, rotori, fumo) |
| `world3d/infra.rs` | Centrali, data center, città, porto, traffico navale e aereo |
| `world3d/front.rs` | Fronti di guerra: contorno unico, zone occupate e linea su mappa e globo |
| `world3d/military.rs` | Task force sugli stretti, carri, navi e caccia al fronte, missili |
| `world3d/particles.rs` | Scie e sbuffi riusati: riserve con un tetto, nessuna entità creata e distrutta a regime |
| `world3d/weather.rs` | Nebbia e nuvole stagionali |
| `world3d/sculpt.rs`, `world3d/textures.rs` | Mesh scolpite e texture PBR procedurali |

### UI, media, persistenza

| Modulo | Ruolo |
|---|---|
| `ui/` | Shell egui modulare (un file per area): `mod.rs` (stati condivisi, `NationUiPlugin`, shortcut, riesportazioni), `shell.rs` (`draw_nation_panel`, geometria, `ShellState`), `labels.rs` (etichette paesi con estensione e fade allo zoom, capoluoghi, contorno provincia per segmento senza spike), `plants.rs` (icone vettoriali 2D centrali su mappa/globo e posizionamento interattivo su terraferma `#69`), `tooltip.rs`, `hud.rs`, `ticker.rs`, `drawer.rs`, `rail.rs`, `map_controls.rs`, `widgets.rs`, `crisis.rs`, `start.rs`, `session.rs`, `actions.rs`, `clock.rs`, `tests.rs` (test UI) |
| `ui/inspector/` | Inspector estero (header uniforme stile modale con bandiera e chiusura `#55`): `mod.rs` (helper, `draw_inspector`, trattati/vertici), `negotiator.rs` (Negoziatore Trattati), `diplomacy.rs`, `intel.rs` |
| `ui/tabs/` | Un modulo per tab: `state.rs` (Stato/Overview), `government.rs` (con modali Nomina/Dossier uniformati), `economy.rs`, `energy.rs` (costruzione interattiva/auto centrali), `politics.rs`, `world.rs`, `war.rs`, `intelligence.rs` (con dossier estero su selezione `#55`), `news.rs` |
| `flags.rs` | Bandiere vettoriali 3:2 procedurali per tutte le 173 nazioni (`draw_flag`/`paint_flag`), nessuna dipendenza esterna |
| `theme.rs` | Token war-room (colori, raggi, spaziature), `apply_theme`, API bottoni/input/meter |
| `artwork.rs` | Illustrazioni embedded (banner, card, miniature) tramite `ArtKey` |
| `credits.rs` | Scheda Crediti con autori, fonti e testi delle licenze |
| `modals.rs` | Modali Pausa, Impostazioni, Salva/Carica, FPS badge; restituiscono esiti puri a `ui/` |
| `overlay.rs` | Stato overlay/modali e scorciatoie da tastiera condivise |
| `icons.rs` | Nomi delle icone; i disegni sono in `assets/ui/icons.svg` |
| `skin.rs` | Texture dell'interfaccia (`assets/ui/`): pannelli, pulsanti, interruttori, icone |
| `portraits.rs` | Ritratti reali RGBA embedded + risoluzione stile web |
| `audio.rs` | Sintesi PCM 48 kHz in memoria: due stem musicali monotraccia da 96 s (80 BPM) — base e tensione — montati con `MusicMixState` e crossfade su guerra/crisi, più SFX e bus/volumi `AudioSettings`; nessun file audio esterno |
| `settings.rs` | `GameSettings` persistente JSON (`audio`, `graphics`: displayMode, quality, capDpr, reducedAnimations, showFps, più `showQuarterlyBriefing` #38), parse per-campo sanificato, profili qualità, FPS meter |
| `shaders/` | Shader WGSL embedded: `atmosphere` (Fresnel), `water` (oceano), `smoke` (fumo e nebbia) |

`GlobePresentation` è una risorsa transitoria separata da `MapMode`: Politica è il
default e Geografica è selezionabile dal dock flottante solo in vista Globo. La
mappa piatta e i sei valori `MapMode` restano invariati; Blue Marble e fill paese
traslucidi si applicano alla presentazione geografica del globo.

La mappa piatta 2D apre e rimane vincolata a pieno schermo (`map_max_fit_height` e
`clamp_map_center` sui bordi reali `[-180, 180] × [y_min, y_max]`): anche allo zoom
minimo la mappa copre l'intero viewport senza margini vuoti esterni. Sul globo 3D
la camera apre sull'Europa (`47°N, 5°E`) e plana con zoom mirato sulla nazione
selezionata (`nation_focus_target`).

## Flusso di simulazione

1. Il clock è `GameClock { day }`; il tempo continuo è in `ClockSpeed` (velocità,
   ora `00..=23` e residuo sub-orario) e viene avanzato da `ui/clock.rs` tramite
   `advance_clock_hours` in base a `GameSpeed::secs_per_hour()` (0.5x 0.60 s/ora =
   14.4 s/giorno, 1x 0.30 s/ora = 7.2 s/giorno, 2x 0.15 s/ora = 3.6 s/giorno, 4x 0.075 s/ora = 1.8 s/giorno,
   8x 0.035 s/ora = 0.84 s/giorno). Allo scoccare delle 24 ore scatta il giorno
   successivo; in pausa il residuo è congelato e i passi manuali avanzano di giorni
   interi.
2. `advance_one_day`/`economy::advance_world` avanza il giorno: sanzioni, guerre,
   shock petrolio, clima, impianti, scioperi, economia giornaliera, intelligence,
   eventi, tempeste solari.
3. L'ultimo giorno del mese mostrato (`GameClock::is_month_end`) `settle_month` chiude i conti nazionali,
   applica modificatori (trattati, gabinetto), fa avanzare la ricerca, aggiorna il
   mercato globale, i blocchi, l'IA maggiore, la diplomazia e l'intelligence.
4. Le azioni del giocatore (leggi, diplomazia, gabinetto, guerra, economia, energia,
   intelligence, mandato) passano da `ui/actions.rs` verso le funzioni pubbliche dei moduli;
   gli esiti diventano `NewsDraft`/`NewsLog` e messaggi di UI (`SaveNotice`/toast).
5. Le entità di rendering (`Nation`, `NationPaint`) leggono lo stato economico;
   `countries.rs` ricalcola i colori quando cambia il modo mappa o quando cambiano le
   economie (colore controllore, modo selezionato, selezione/hover).

## Blocco 5: stato, KPI, diplomazia e media

- **Snapshot Day-0 e KPI**: `opening_snapshot`/`opening_news`/`opening_treaties`
  sincronizzano menu, HUD e reset con il primo giorno. `compute_nation_breakdowns`
  produce `NationKpiBreakdowns` (PIL, cassa, debito/spread, energia, consenso) con
  `KpiFactor` e `KpiTone`; `LAFFER_PEAKS` e `laffer_rate` (curva a campana #42)
  alimentano fisco, rendita e badge/barra Laffer della UI. La ricerca ha tre linee
  (`research[3]` / `research_done[3]`) con programma attivo selezionabile
  (`active_research`, #10) avanzato a fine mese da `advance_research` con soglie
  100/120/90.
- **Clima e risorse**: `ClimateState` (CO2, riscaldamento, emissioni di riferimento)
  viene aggiornato da `advance_climate`; `crop_conditions` deriva resa e stress
  agricolo mensile. `economy.rs` tiene i bilanci delle risorse (`ResourceBalance`) e
  gli impianti energetici; la tempesta solare di `events.rs` imposta
  `EventState.solar_storm_days`/`NationEconomy.grid_shock`, riducendo sole ed eolico
  finché il contatore giornaliero non torna a zero.
- **Sanzioni e blocchi**: `IntelState::sanction_instruments` registra pacchetti per
  strumento (`Trade`, `Finance`, `Energy`) con fallback ai tre strumenti per i save
  vecchi; `sanction_pressure` alimenta `sanction_trade`/`sanction_finance`/
  `sanction_energy` in `NationEconomy`. `blocs::review` riassegna mensilmente
  `NationEconomy.bloc` (`BlocId`) in base ad alleanze, relazioni, commercio,
  sanzioni e guerre.
- **Trattati, vertici e storico**: `evaluate_treaty_acceptance` calcola probabilità,
  fattori e blocco; `propose_detailed_treaty`, `renew_treaty` e `revoke_treaty`
  applicano costi/effetti e restituiscono `TreatyActionResult`. I vertici usano
  `SummitTrack::ORDER`/`meta` (6 track: Capi di Governo, Esteri, Economia, Energia,
  Difesa, Intelligence), `summit_official`, `summit_cooldown_remaining`,
  `hold_summit`/`hold_summit_roll` (seam con roll iniettato nei test) e registrano
  `ExchangeRecord` in `DiplomacyState.exchange_log` (cap 50, più recente in testa).
- **News strutturate**: `NewsDraft` viene convertito in `NewsItem` (giorno,
  categoria, gravità, titolo, corpo, nazione) e conservato in `NewsLog` (max 100)
  salvato per intero accanto ai tuple `(day, text)`; i save legacy senza prefisso
  vengono letti come `general`/`info`.

## UI, azioni e lettura dello stato

`WorldResources` (`ui/shell.rs`) raccoglie per nome le risorse del mondo simulato.
`PlayerNation` (`economy.rs`) è la nazione in gioco: la cambiano solo nuova partita, caricamento e
ritorno al menu. La simulazione non la legge: riceve il codice come primo parametro, o da
`WorldDay::player` in `sim::advance_day`. `NativeSave::apply` controlla tutto prima di scrivere:
un caricamento fallito non cambia né la nazione né il mondo.
`game_blocked_by_window` (`ui/clock.rs`) è l'unica definizione di «una finestra blocca il
gioco»; `time_blocked` è lo stesso controllo senza i dialoghi del Governo, dietro ai quali il
tempo scorre.

`NationUiPlugin` non mantiene una copia parallela della simulazione: a ogni frame
legge i componenti e le risorse Bevy (`NationEconomy`, `GameClock`, `GameSettings`,
`ClimateState`, `ActiveWars`, `IntelState`, `DiplomacyState`, `CampaignState`,
`EventState`, `MandateState`, `NewsLog`) e chiama le API pure dei moduli. I pannelli
sono quindi una vista dello stesso stato salvato in `NativeSave`.

La shell di gioco è composta da aree egui flottanti: HUD in alto con 5 KPI
cliccabili e popover di breakdown, rail a sinistra, drawer dei contenuti, inspector
estero a destra (con Negoziatore Trattati/Vertici/Storico), dock della mappa con
modalità colore e legenda, ticker notizie in basso; i modali (Pausa, Impostazioni,
Salva/Carica, Crisi, Esito, Dossier/Nomina) stanno sopra con backdrop e blocco
puntatore. `modals.rs` restituisce esiti puri, `overlay.rs` gestisce stato e
scorciatoie, `theme.rs` applica i token, `icons.rs`/`portraits.rs` forniscono
icone e ritratti embedded. La verifica visiva resta manuale.

## Dati e asset

Embedded nel binario (nessuna cartella esterna necessaria a runtime):

- `native/assets/world_2026.json` (~3.1 MB): seed delle 173 nazioni, trattati,
  agenzie, politici, dati economia/clima/energia;
- `native/assets/admin1.json` (~3.1 MB): regioni admin-1 per provincia/hover;
- `native/assets/world_countries.geojson` (~3.9 MB): confini paese 50m;
- `native/assets/rivers_lakes.bin` (~317 KB): fiumi e laghi 1:10m, generato da
  `native/tools/build_rivers.py`;
- `native/assets/portraits_hd/*.png`: 103 ritratti fittizi 512×512 (`include_bytes!`);
- `native/assets/art_hd/*.png`, `native/assets/art_rgba/*.rgba`: illustrazioni fittizie;
- `native/assets/licenses/`: testi delle licenze mostrati nella scheda Crediti;
- `native/src/assets/earth/blue_marble_5400x2700_bc7.ktx2`: 13 livelli mipmap BC7 generati
  da `native/tools/build_blue_marble_ktx2.py`. Il sorgente `world.topo.bathy.200401.3x5400x2700.png`
  resta nella stessa cartella ma non è incorporato. Immagine NASA Blue Marble: Next Generation, gennaio 2004, pubblico dominio; attribuzione Reto
  Stöckli / NASA Earth Observatory;
- `native/src/assets/models/*.glb`: 24 modelli 3D (censimento in
  `native/assets/authoring/README.md`, crediti in `CREDITS.md` della stessa cartella);
- gli shader WGSL di `native/src/shaders/` (`embedded_asset!`).

Il codice usa `include_str!`/`include_bytes!` per dati e ritratti, e
`embedded_asset!` per shader, PNG, KTX2 e GLB: non legge asset esterni da
`CARGO_MANIFEST_DIR` a runtime. L'unica eccezione facoltativa è la cartella `models/`
([BLENDER-ASSETS-GUIDE.md](BLENDER-ASSETS-GUIDE.md)). I file sorgente restano nel repository per
rigenerazione e test. Gli asset visuali elencati sopra sono embedded nel binario;
un eventuale `.blend` è solo sorgente di authoring e non viene caricato a runtime.

## Stato Bevy (risorse e componenti)

- **Stati** (`GameStatePlugin` in `game.rs`): `PlayPhase` (Menu/Running) e `MapView`
  (Globe/Map). Si leggono con `State<..>` e si cambiano con `NextState<..>`: il passaggio
  avviene all'inizio del frame successivo. I sistemi che servono solo in partita usano
  `run_if(in_state(PlayPhase::Running))`; `OnExit(PlayPhase::Running)` toglie le entità
  della partita e azzera le chiavi di sincronizzazione.
- **Ordine in `Update`** (`GameSet`): `Sim` (input e giorno di gioco) → `SyncWorld`
  (navi, rotte, fronti, impianti seguono il mondo simulato) → `Animate` (movimento ed effetti).
- **Risorse**: `GameClock`, `ClockSpeed`, `MapMode` (6 modi), `GameSettings`, `GlobalMarket`, `ClimateState`,
  `ActiveWars`, `IntelState`, `DiplomacyState`, `CampaignState`, `EventState`,
  `MandateState`, `NewsLog`, `SaveNotice`, `UiOverlayState`, `NationFocus`.
- **Componenti**: `Nation` (ISO, nome, forma, mesh), `NationEconomy` (libro contabile
  e stato politico/economico), `NationPaint` (materiali/mesh), `GlobeSurface`,
  `MapSurface`, `AtmosphereSurface`, `StarsSurface`, entità navi/aerei/rotte.
- Il picking usa `MeshPickingPlugin` più il filtro `ShellPointerBlock`: HUD, dock,
  rail, drawer e ticker non lasciano passare i click alla mappa sottostante.

## Salvataggi e impostazioni

- Formato: `NativeSave` con `day`, `hour`, mercato, clima, guerre, intelligence, diplomazia,
  campagna, eventi, mandato, `player_iso`, notizie e nazioni; i campi aggiunti dopo
  il formato iniziale usano `#[serde(default)]` (anche in `DiplomacyState`,
  `IntelState` e `NationEconomy`) così i save vecchi vengono idratati con i default.
  Test dedicati in `save.rs` coprono old-save senza notizie, senza ordini di guerra,
  senza identità politici/cooldown, senza roster completo e senza storico UE/
  strumenti di sanzione. Validazione su day, ISO, range numerici, duplicati.
- Multi-slot e backup (`#61`): `SaveFile` con `version` (`SAVE_VERSION`), `slot`,
  `savedAt`, `meta` e `data`; nomi file con `sanitize_slot`; `scan_save_slots`
  ordina gli slot validi dal più recente e segnala i file JSON danneggiati o con
  versione incompatibile (`SaveSlotDiagnostic`); `export_save_backup` e
  `import_save_backup` gestiscono backup in `saves/backups/`; il vecchio `slot.json`
  viene migrato al primo avvio con copia `.bak`.
- Percorsi: `save::runtime_base_dir()` = cartella crate in debug
  (`native/saves`, `native/_userdata`), cartella dell'EXE in release
  (`saves/`, `_userdata/` accanto all'eseguibile portable).
- Impostazioni: `native/_userdata/settings.json` in debug, `_userdata/settings.json`
  in release; parse per-campo con default e clamp.

## Test e verifica

- Unit test dentro i moduli Rust (motore, parsing, formule, salvataggi, UI pura,
  geometria, audio synth); si eseguono con `cargo test` in `native/`.
- Test headless di rendering/grafica (`native/src/render_headless.rs`): verificano
  che componenti rendering (Nation, NationPaint, NationCentroid), colori nazioni,
  mesh bordi ribbon e picking siano costruibili, deterministici e finiti senza
  GPU né display. Su Windows lo stesso file compila i tre shader WGSL nel renderer vero,
  con l'adattatore software WARP.
- `bench.rs` (`--bench <scena>`) misura tempi di frame, entità e tick su scene fisse.
- Nessun test automatico di rendering visivo/UI/hardware: la verifica visiva/
  uditiva è manuale (screenshot in `docs/`).
- Per l'upgrade visuale non sono ancora verificati a schermo/runtime
  l'aspetto della GUI, il passaggio Globo↔Mappa, orientamento/cucitura della
  texture, picking, FPS o memoria.
- Gate CI e comandi in [BUILD.md](BUILD.md); regole di lavoro in
  [CONTRIBUTING.md](CONTRIBUTING.md).
