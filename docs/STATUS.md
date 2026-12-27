# Stato GeoNexus — 2026-12-27

Fotografia del progetto sul motore Rust nativo. Base: `main` a `d5e3369` (con
PR #44–#48, PR #68, PR #72 per `#58`/`#59`/`#60`, `#42`, `#5`, `#6`, `#8`, `#9`,
`#10`, `#22`, P3 `#38`/`#37`/`#36`, orologio 24h, issue `#69`, `#55`, `#61`,
`#11`, 63 ritratti HD anti-sgranatura Lanczos-2, Satellite ISS puro, ottimizzazioni
FPS e fix `planes.rs`) più etichette del globo 3D incollate/curvate lungo la
superficie sferica con culling rigoroso dell'emisfero frontale e camera
sincronizzata senza lag. Il codice TypeScript è congelato e non fa più parte
del piano di sviluppo (vedi [LEGACY-TYPESCRIPT.md](LEGACY-TYPESCRIPT.md)).

## In una frase

GeoNexus 2026 è un simulatore geopolitico, economico, energetico e parlamentare
client-side, ora implementato come app desktop Rust con Bevy 0.20.1 e egui 0.43.2
(`bevy_egui`): mappa strategica piatta in stile Hearts of Iron IV e globo 3D
selezionabile, 173 stati sovrani del mondo 2026, mondo simulato giorno per giorno
con economia mensile, politica, diplomazia, intelligence, guerra, salvataggi e audio
procedurale in memoria.

## Cosa c'è nel motore nativo

| Area | Stato attuale | Moduli principali |
|---|---|---|
| Simulazione mondo 2026 | 173 nazioni seminate da `native/assets/world_2026.json` (embedded nel binario); tick giornaliero e chiusura mensile | `economy.rs`, `game.rs`, `blocs.rs`, `events.rs` |
| Economia e fisco | PIL, crescita, inflazione, disoccupazione, debito/PIL, spread, cassa, bilancio, **dashboard Ministero dell'Economia** (rating sovrano `AAA..CCC`, regime macro, barra Entrate vs Spesa+Interessi), 6 leve fiscali + 7 voci di spesa unificate nella **Manovra di Bilancio** (`TaxManeuverDraft`/`confirm_tax_maneuver` con consenso persistito nei gruppi sociali e shock `#42`/austerità), curva di Laffer a campana (`#42`), **ricerca selettiva su 3 programmi** (`active_research`, `#10`), **rigenerazione CP ricalibrata** (`monthly_political_capital_gain`, `#36`), inflazione/mercato, shock petrolio, clima e siccità, **rappresaglia IA a sanzioni** (`#6`); snapshot Day-0 sincronizzato con news (inclusa categoria `"ai"`) e breakdown KPI per HUD (`compute_nation_breakdowns`) | `economy.rs`, `ui/tabs/economy.rs` |
| Energia | Riserva energetica, **bilanciamento carico base vs intermittenti** (`intermittent_grid_penalty` sopra 60%/72% con accumuli), **affidabilità reale dei fornitori energetici** (`compute_partner_energy_reliability`, `#38`), prezzo elettricità, centrali (Gas, Carbone, Solare, Eolico, Idro, Nucleare) con **slot energetici per regione reale (1–10 slot + potenziamento `+1 Slot`)** (`region_max_slots`, `expand_player_region_slot`, `build_player_plant_in_region`), **posizionamento interattivo su terraferma** (`ui/plants.rs`, `#69`) con rilevamento regione/slot live e icone 2D/3D per tipologia, dismissione/costruzione, **blocco sovrapposizione siti** (`plant_at` + `build_player_plant_in_region` rifiuta coordinate duplicate) e **validazione terraform a livello motore** (`contains_point` su `CountryLandIndex`; rifiuta siti in mare o territorio estero) con test dedicati, UI KPI/mix/card impianti; marker 3D globo ridotti a piccoli dischi piatti | `economy.rs`, `ui/plants.rs`, `ui/tabs/energy.rs`, `globe.rs` |
| Politica e istituzioni | Governo/opposizione, **Parlamento dinamico** (`#37`: iter 15–30 gg `ActiveBill`, franchi tiratori su margini stretti, negoziazione con singoli partiti, **Coesione di Coalizione** con rischio dimissioni/crisi, **abrogazione leggi** `repeal_law`), gruppi sociali, scioperi, elezioni, campagna, azioni parlamentari di opposizione (incluso Ostruzionismo), **Promesse di Legislatura (3)** anche in Governo Subito, **caduta governo → Opposizione giocabile**, **Crisi del Debito/Commissariamento** a 3 scelte e **Rapporto Trimestrale** opzionale (`#38`), gabinetto (9 ministeri, 14 tratti, 4 direttive con **trade-off reali** `#36`, Rapporto Intelligence estero `#9`, scandali, tecnocrati), politici e ritratti su 17 culture (pool rumeno `#22`) | `politics.rs`, `laws.rs`, `cabinet.rs`, `campaign.rs`, `mandate.rs`, `politicians.rs`, `politician_pools.rs`, `portraits.rs` |
| Diplomazia e intelligence | 11 azioni diplomatiche (alleanza con news e test `#5`), 12 trattati in apertura + negoziazione (valutazione probabilità/fattori, proponi, rinnova, revoca), vertici ufficiali su 6 track con cooldown, **contropartite/condizioni reali** (`#36`) e storico (`exchange_log`), alleanze (UE, NATO, G7, BRICS+, ASEAN, MERCOSUR), proposta Federazione Europea, sanzioni (commercio/finanza/energia) con rappresaglia IA (`#6`), agenzie e operazioni intelligence | `diplomacy.rs`, `foreign.rs`, `intel.rs`, `blocs.rs` |
| Guerra | Fronti attivi (apertura Russia-Ucraina), difesa in pace (`#32`), dichiarazione/pace con costi in Capitale Politico, **co-belligeranti alleati** (`WarFront.allies`, `#8`), direttive e priorità rinforzi, briefing tattico, trattati a capitolazione (status quo, riparazioni, occupazione, annessione), difesa alleati dinamica, colore controllore | `war.rs`, `foreign.rs`, `economy.rs`, `countries.rs`, `ui/` |
| Mappa e globo | Globo 3D (avvio centrato sull'Europa, drag verticale diretto) e mappa piatta 2D full-screen con clamp rigido ai bordi, entrambi in modalità **Politica** pulita di default con toggle **`Satellite` ISS puro** (NASA Blue Marble senza fill politici né legenda colori), bagliore costiero smorzato, confini terrestri e coste separati sottili/definiti, palette calde su 6 modi colore, etichette nazioni **in italiano con rilievo 3D oro-champagne** e fade trasparente in zoom-in (single-shaping + cache ancore/candidati per FPS), 52 mari/oceani in corsivo serif, **capoluoghi a tier** con losanga dorata per le capitali e pin argento-avorio con pill scuro (`cities.rs`), evidenziazione provincia segmento-per-segmento senza artefatti di giunzione, atmosfera Fresnel WGSL a doppio rim, icone centrali 2D/3D su terraferma (`CountryLandIndex`) + **pill regionali cliccabili `used/max` su mappa/globo** durante la costruzione (`ui/plants.rs`), legenda contestuale vista, graticola, stelle, camera orbitale con easing e focus nazione in Nuova Partita | `countries.rs`, `map.rs`, `globe.rs`, `cities.rs`, `camera.rs`, `picking.rs`, `view.rs`, `ui/plants.rs`, `shaders/atmosphere.wgsl` |
| Mare e rotte | Rotte marittime A* su griglia terra/mare 0.5°, navi mercantili e aerei come sagome 3D lungo le rotte, archi rotta trade/energia/guerra | `sea.rs`, `ships.rs`, `planes.rs`, `routes.rs`, `icon_mesh.rs` |
| Shell e UI | HUD 68px con **173 bandiere vettoriali satinate** (`flags.rs`) e 5 KPI ingranditi **centrati al centro** con breakdown popover in cache e **pulsante `?` guida principianti**, font UI geometrico semi-quadrato più grande su tutta la UI (`theme.rs`), data con pill `IN PAUSA`, clock Pausa/1x/2x/4x/8x con `selected-paused`, rail flottante allargato (`82×62`) con icone `22px` e badge, drawer flottante `clamp(540,40vw,660)`, inspector estero flottante (`400px`) con **ritratto HD del Capo di Governo estero**, header modale standardizzato (`#55`) e Negoziatore Trattati/Vertici/Storico, tab Politica, Intelligence (con guide in italiano chiaro) e Guerra (fix pulsanti doppi) con **14 illustrazioni AI** (`artwork.rs`), ticker full-width a 5 news cliccabili, tab Notizie con **miniature AI** e categoria **`Intelligenza Artificiale`**, **63 ritratti politici HD in PNG nativo (512–768px) con downsampling anti-sgranatura Lanczos-2 per fascia di pixel** (`texture_for_size`) e leader mondiali unici per nazione senza duplicati né leak tra paesi confinanti, Overview ingrandito con strip KPI e catena causa-effetto, tooltip clampato, modali theme con backdrop corretto, schermata iniziale flottante con titolo **3D estruso** integrata sulla mappa | `ui/`, `artwork.rs`, `flags.rs`, `portraits.rs`, `theme.rs`, `modals.rs`, `overlay.rs`, `icons.rs` |
| Audio | Musica procedurale in PCM 48 kHz in memoria: 2 stem di 96 s (80 BPM) — base a 4 sezioni su progressione Dm–Bb–F–C–Gm–Dm–Bb–A e stem di tensione attivato da guerra/crisi con crossfade — più SFX UI/allerta invariati; nessun file audio, nessuna dipendenza | `audio.rs` |
| Salvataggi e impostazioni | Save multi-slot validati in JSON con diagnostica slot corrotti/incompatibili in UI, rimozione sicura, timestamp formattati e **Export/Import backup** (`#61`); in sviluppo in `native/saves/` e `native/_userdata/`, nella build release accanto all'EXE; migrazione del vecchio slot singolo | `save.rs`, `settings.rs`, `overlay.rs`, `modals.rs` |

## Blocchi di porting

I quattro blocchi richiesti sono implementati e passati in code review del lead il
2026-12-24 (esito PASS, con fix minori applicati e riverificati):

| Blocco | Contenuto | Review |
|---|---|---|
| 1 | Comando di Guerra e Capitolazione | PASS con 2 fix |
| 2 | Governo, Gabinetto e Missioni Ministeriali | PASS |
| 3 | Diplomazia 1.1.0, Parlamento ed Economia in UI | PASS con 2 fix |
| 4 | Shell di partita, Salvataggi, Audio e Comandi | PASS con 1 fix |
| 5 | Allineamento web `573eaa5` (Day-0, KPI/Laffer/voti, flussi), audit UI pass A/B/C1/C2, negoziazione trattati + vertici/storico, musica a due stem, fix runtime | implementato; checkpoint storico `e5deb6b`: 304 test; branch feature rebased nel complesso: 325 test nei gate indipendenti più recenti; verifica visiva/uditiva in attesa |

Dettaglio concetto-per-concetto e residui dichiarati:
[TRACK-MIGRAZIONE-NATIVA.md](TRACK-MIGRAZIONE-NATIVA.md).

**In attesa:** verifica visiva/uditiva e dichiarazione "fatto". Sul
branch dell'upgrade visuale non sono stati verificati a schermo o a runtime
la resa GUI, il passaggio Globo↔Mappa (incluso l'isolamento della texture),
l'orientamento/cucitura Blue Marble, il picking, gli FPS o la memoria. I gate Rust
non sostituiscono questi controlli manuali; resta in attesa anche la verifica dei
pannelli, delle modali e dell'audio del porting.

## UI e rifiniture

- Restyle UI e ritratti reali (23 JPG 320x320 convertiti in RGBA 160x160 e
  embedded) sono nel commit `de7edab`.
- **Issue #28 (mappa 2D)**: legenda dock con campioni discreti/gradiente dagli
  stop reali di `countries.rs`, gerarchia etichette nazione/province e fade
  progressivo allo zoom ravvicinato implementati sul branch
  `feat/issue-28-mappa-2d`; in attesa di verifica visiva (non
  dichiarato fatto).
- Audit UI nativo (`docs/track/ui-audit-2026-12-24.md`) chiuso nel working tree con
  i pass A/B/C1/C2 (HUD/ticker/Overview, Laffer/Parlamento/Politica/Intel/Energia/
  Mondo, inspector/negoziatore/Dossier-Nomina, shell flottante). Residui minori e
  deviazioni sono tracciati in [TRACK-MIGRAZIONE-NATIVA.md](TRACK-MIGRAZIONE-NATIVA.md).
- Issue #30 (globo 3D, branch `feat/issue-30-globo-3d`): texture procedurali
  equirettangolari per oceano e rilievi neutri moltiplicati sui colori politici,
  doppio rim atmosferico Fresnel (freddo + ottone), etichette globo con budget per
  zoom e declutter che evita la shell, marker 3D delle centrali per giocatore e
  selezione con tooltip tipo/GW e toggle "Centrali", legenda contestuale Globo
  3D/Mappa 2D. Implementata sul branch, gate Rust verdi (314 test); verifica visiva
  e screenshot in attesa.
- Lista di lavori aperti e priorità: [ROADMAP.md](ROADMAP.md).
- UI nativa modulare (issue #13): il monolite `ui.rs` è stato diviso in
  `native/src/ui/` (`mod.rs`, `shell.rs`, `start.rs`, `hud.rs`, `inspector/`,
  `tabs/` per tab, `actions.rs`, `clock.rs`, `tests.rs`) senza cambiare
  comportamento né API pubblica; gate verdi (333 test). La verifica visiva a
  schermo resta manuale.

## Blocco 5 — allineamento web `573eaa5`, UI, trattati e musica

- **Motore #26/#34/#29/#35**: snapshot Day-0 deterministico usato da menu/HUD/reset
  (`opening_snapshot`, `opening_news`, `opening_treaties`), 5 news iniziali live,
  `oil_shock` 5, breakdown KPI (`KpiFactor`, `KpiBreakdown`, `NationKpiBreakdowns`,
  `compute_nation_breakdowns`), `LAFFER_PEAKS`/`laffer_rate`, vote factors e
  `primary_reason`, `OppositionAction::Obstruction`, sync trattati Trade/Energy,
  `NewsLog` strutturato con parsing retrocompatibile dei save.
- **Trattati e vertici**: `evaluate_treaty_acceptance`, `propose_detailed_treaty`,
  `renew_treaty`, `revoke_treaty`, `ExchangeRecord` + `DiplomacyState.exchange_log`
  (cap 50), UI Negoziatore Trattati con tab Trattati/Vertici/Storico e griglia
  `Vertici tra Funzionari` a 6 track nell'inspector.
- **UI**: pass A (HUD 5 KPI cliccabili + popover, pausa/pill/selected-paused, ticker
  multi-news full-width, Notizie a card+filtri, Overview KPI/catena, sparkline,
  footer drawer, load, Start, tooltip, FPS, clear hover), pass B (Laffer UI,
  Parlamento/voti, azioni opposizione, Intelligence, Energia, Mondo paginato,
  widget/tema/icone), pass C1 (inspector estero, Negoziatore, Dossier/Nomina modali),
  pass C2 (rail/dock/drawer/inspector flottanti).
- **Musica**: due stem procedurali da 96 s (base 4 sezioni Dm–Bb–F–C–Gm–Dm–Bb–A;
  tensione su guerra/crisi con transizioni morbide), volumi coerenti con
  `AudioSettings`; SFX invariati.
- **Fix trovati in verifica runtime del lead**: rail flottante tagliato dai 400px di
  default dell'`Area` (ora `default_size`), ordine/layout controlli velocità HUD,
  backdrop modali in `Order::Middle` (prima un click sul backdrop lo portava sopra la
  finestra Foreground bloccando i click su crisi/esito).
- Inventario e stato: `docs/track/blocco5-573eaa5-inventario.md`,
  `docs/track/ui-audit-2026-12-24.md`, dettaglio concetti e residui in
  [TRACK-MIGRAZIONE-NATIVA.md](TRACK-MIGRAZIONE-NATIVA.md). **Non è dichiarato
  "fatto"**: la verifica visiva e uditiva resta.

## Issue #32 - Difesa in pace, Manovra economica e stinger audio

Implementata sul branch `feat/issue-32-sistemi-profondita` (worktree issue-32,
base `8e37663`), **in attesa della verifica visiva/uditiva**:

- **Difesa in pace** (`war.rs`, `draw_tab_war`): postura Deterrenza/Prontezza,
  priorità di modernizzazione Terra/Aria/Mare, aiuti militari ($2.5B) e
  finanziari ($4.0B) alle nazioni in conflitto con effetti su relazioni, cassa
  e forze; comandi bloccati all'Opposizione. Campi `defense_posture` e
  `defense_priority` su `NationEconomy` con `serde(default)` per i save vecchi.
- **Manovra economica** (`economy.rs`, `draw_tab_economy`): ogni slider fiscale
  mostra gettito stimato per singola imposta e variazione attesa di saldo,
  consenso e inflazione; le modifiche si accumulano in bozza UI
  (`TaxManeuverDraft`) e si confermano come Manovra con costo in CP (4 + 2 per
  misura extra, max 14) e reazione parlamentare, oppure si annullano.
- **Stinger audio** (`audio.rs`, `ui.rs`): 5 nuovi `SfxKind` PCM in memoria
  (`LawPassed`, `LawRejected`, `TreatySigned`, `Scandal`, `CriticalAlert`) con
  durate dedicate e test di determinismo/non silenzio; agganciati ad
  approvazione/respingimento legge, firma trattato, scandalo e allerta critica.
  SFX esistenti e relative durate invariati.
- Test dedicati aggiunti (312 totali, 0 falliti). **Non dichiarata "fatta"**:
  verifica runtime a schermo e audio su device reale resta.

## Build, release e dipendenze

- Dipendenze Cargo dirette: tutte già alla latest stable al 2026-12-24
  (`bevy 0.20.1`, `bevy_egui 0.43.2`, `geo 0.34.0`, `geojson 1.0.0`,
  `serde 1.0.230`, `serde_json 1.0.157`); `Cargo.lock` committato.
  Dettaglio e politica in [DEPENDENCIES.md](DEPENDENCIES.md).
- Asset pesanti (`world_2026.json`, `admin1.json`, `world_countries.geojson`) e
  ritratti sono ora inclusi nel binario con `include_str!` / `include_bytes!`: l'EXE
  release è autonomo, senza cartella `assets`.
- Anche `ship_cargo_a.glb` (Kenney Watercraft Kit, CC0 1.0; credito facoltativo
  “Watercraft Kit by Kenney”) e la PNG Blue Marble (NASA Blue Marble: Next
  Generation, gennaio 2004; pubblico dominio, attribuzione Reto Stöckli / NASA
  Earth Observatory) sono asset runtime embedded. `.blend` è solo authoring, non
  viene caricato a runtime. Crediti e fonti sono in
  `native/src/assets/ships/CREDITS.md` e `native/src/assets/earth/CREDITS.md`.
- In build release i file scrivibili (`saves/`, `_userdata/`) stanno accanto all'EXE
  (portable); in sviluppo restano in `native/saves` e `native/_userdata`.
- CI: `.github/workflows/native.yml` (fmt, clippy, test, build release, cargo-deny,
  validazione risorse agenti); repo canonico di sviluppo e CI è
  `andreimariocojocaru/GeoNexus` (Never-lab resta origine dei branch, il suo `main`
  è fermo al pre-Rust). Release nativa: `.github/workflows/native-release.yml`, con
  gli stessi gate (fmt/clippy/test + deny) a blocco di build e publish su tag.
  Cache CI: `rust-cache` + `sccache` (cache GitHub); linker `lld-link` se presente
  nel runner, altrimenti `link.exe` MSVC. In locale, alias veloci in
  `.cargo/config.toml` (`check-fast`, `run-dev`/`build-dev` con dynamic linking).
  La vecchia workflow Electron (`build-windows.yml`) è stata rimossa il 2026-12-24
  (vedi LEGACY-TYPESCRIPT e BUILD).
- Manutenzione dipendenze: `.github/dependabot.yml` (Cargo settimanale, GitHub
  Actions mensile); nessun bot npm sul codice congelato.

## Baseline storica e5deb6b (2026-12-24)

### Giro 2026-12-26 — Issue `#69`, `#55`, `#61`, `#11` + Mappa/Globo/Bandiere/Capoluoghi

Sopra `origin/main` (`5b0f3cb`), solo motore Rust (`native/`) e `docs/`:

- **`#69` (Corrente — centrali elettriche)**:
  - Rimossi i grandi cilindri gialli sproporzionati su globo/mappa; sostituiti con
    badge vettoriali 2D dedicati per tipologia (`ui/plants.rs::paint_plant_badge`,
    visibili su Mappa 2D e Globo 3D con toggle dock `Centrali`) e piccoli marker 3D
    compatti taggati `GlobeSurface` in `globe.rs`.
  - Aggiunto `CountryLandIndex` (`countries.rs`) con verifica punto-in-poligono e
    campionamento `sample_land_sites` rigorosamente su terraferma (niente più
    anelli concentrici in mare).
  - Modalità di posizionamento interattivo (`PlantPlacementState`,
    `draw_plant_placement_overlay`, `economy.rs::build_player_plant_at` con
    `lat`/`lon` opzionali `#[serde(default)]`): dal tab Energia il pulsante
    `Posiziona` apre il banner con validatore live verde/rosso terra/acqua e click
    su mappa/globo (`Esc`/tasto destro annulla; disponibile anche `Auto`).
- **`#55` (Intelligence estero & standard modali)**:
  - `intel.rs::TargetIntelSummary`, `Agency::target_summary`,
    `Agency::active_network_targets`: il tab Intelligence (`ui/tabs/intelligence.rs`)
    e l'inspector (`ui/inspector/intel.rs`) mostrano dossier di target estero,
    operazioni/reti attive, stato vuoto chiaro e vista sola lettura all'Opposizione.
  - Standardizzati header ottone con bandiera e pulsante chiusura `X` dell'inspector
    estero (`ui/inspector/mod.rs`) e delle modali Dossier/Nomina
    (`ui/tabs/government.rs`) con chiusura coerente su backdrop e `Esc`.
- **`#61` (Salvataggi, validazione e backup)**:
  - `save.rs::scan_save_slots`, `SaveSlotDiagnostic`, `SaveScanReport`,
    `check_save_version`, `format_saved_timestamp`, `export_save_backup`,
    `list_backup_files`, `import_save_backup`, `delete_corrupted_file`, campo
    `nation_iso` in `SaveMeta`.
  - La modale Salva/Carica (`modals.rs`, `overlay.rs`, `ui/session.rs`) espone
    timestamp leggibili, bandiere nazionali, avvisi espliciti sui file corrotti o
    incompatibili con rimozione sicura, e funzioni di Export/Import backup.
- **`#11` (Documentazione architettura)**:
  - Aggiornato `docs/ARCHITECTURE.md` al motore Rust nativo, al Blocco 5 e ai
    nuovi moduli `cities.rs`, `flags.rs` e `ui/plants.rs`.
- **Mappa, Globo, Menu iniziale, Bandiere e Capoluoghi**:
  - **Avvio sull'Europa e menu integrato**: camera iniziale puntata sull'Europa
    (`47°N, 5°E`, distanza `5.1`), etichette paesi visibili già nel menu iniziale
    con pannello flottante inserito sulla mappa (`ui/start.rs`, `camera.rs`).
  - **173 bandiere vettoriali** (`flags.rs`): disegni dedicati 3:2 per tutte le
    173 nazioni di `world_2026.json` senza nuove dipendenze Cargo, usati in Nuova
    Partita, HUD, Dossier, Inspector, Tooltip, Mondo, Guerra, Pausa e Salvataggi.
  - **Focus nazione in Nuova Partita**: click su una nazione nella lista (es.
    Italia, Stati Uniti) centra e zooma fluidamente anche col cursore sul menu,
    con framing continentale dedicato (`camera.rs::nation_focus_target`).
  - **Drag globo corretto**: rimossa l'inversione verticale nella rotazione con
    trascinamento mouse (`camera.rs::apply_orbit`).
  - **Mappa 2D a pieno schermo**: `initial_map_frame`, `sync_camera_mode` e
    `clamp_map_center` riempiono l'intero viewport senza margini vuoti esterni e
    bloccano pan/zoom-out entro i confini della mappa.
  - **Palette più calde e confini raffinati**: colori politici e tematici più
    caldi e leggibili (`countries.rs`) con confini più sottili e definiti su Mappa
    2D (`map.rs`) e Globo 3D (`countries.rs`).
  - **Etichette paesi e capoluoghi**: nomi dei paesi scalati lungo l'estensione
    del paese con fade trasparente allo zoom ravvicinato (`ui/labels.rs`);
    massimo 5 capoluoghi reali per ciascuna delle 173 nazioni (`cities.rs`,
    es. Italia: Roma, Milano, Torino, Napoli, Palermo; Francia: Parigi, Lione,
    Marsiglia, Lille, Bordeaux; Spagna: Madrid, Barcellona, Valencia, Siviglia,
    Bilbao).
  - **Fix riga dorata obliqua su Irlanda del Sud**: `draw_province_highlight`
    (`ui/labels.rs`) disegna ora bordo segmento-per-segmento (`clipped_segment_pieces`
    + `line_segment`, eliminando lo spike miter sul vertice a 180° di Munster
    `IE-M`) e seleziona la provincia tramite `hovered_province_index` (`picking.rs`).

  - **Tipografia HOI4 (font serif, mari e capoluoghi)** e **bordi separati**:
    - Font cartografici dedicati caricati a runtime in `theme.rs` (`Palatino Linotype Bold` per i paesi, `Palatino Linotype Bold Italic` per oceani e mari, `Georgia Bold` per i capoluoghi, con fallback cross-platform).
    - Nomi dei paesi in maiuscolo serif estesi sull'estensione del territorio con inclinazione lungo l'asse principale (`countries.rs::resolve_nation_label_anchor`, `ui/labels.rs::paint_nation_label_hoi4`), mantenendo il fade trasparente allo zoom ravvicinato.
    - 52 etichette in italiano di oceani, mari, golfi e canali (`WORLD_SEA_LABELS`, inclusi `OCEANO INDIANO`, `OCEANO PACIFICO`, `OCEANO ATLANTICO`, `MAR MEDITERRANEO`, `MAR ADRIATICO`, `MAR TIRRENO`, ecc.) su Mappa 2D e Globo 3D.
    - Capoluoghi con pallino rosso (capitale con centro avorio) e font serif più grande e leggibile (`city_label_font`, `paint_city_marker`).
    - Separazione tra confini terrestri internazionali e linee di costa su Mappa 2D (`map.rs`, `FLAT_BORDER_HALF_WIDTH = 0.036`, `COAST_BORDER_HALF_WIDTH = 0.022`, micro-highlight interno, cap ridotto a `0.35`) e Globo 3D (`countries.rs`, `BORDER_HALF_WIDTH = 0.00125`, `COAST_HALF_WIDTH = 0.00080`).

  - **Overhaul visivo/UI/gameplay (2026-12-26, post-`10f7965`)**:
    - **Mappa Politica pulita di default + `Satellite` opzionale** (`map.rs`, `globe.rs`, `countries.rs`, `ui/shell.rs`): rimossi gli overlay montuosi marroni 3D (`MapMountainRelief`, `GlobeMountainRelief`, inclusa la catena himalayana tra Cina/India/Pakistan); Mappa 2D e Globo 3D usano la vista **Politica** pulita di default, mantenendo il pulsante `Satellite` (NASA Blue Marble) nel dock per entrambe le viste (`MapPresentationAssets` / `sync_map_presentation`).
    - **Font geometrico più grande, titolo e nomi paesi 3D, rail e HUD centrato** (`theme.rs`, `ui/start.rs`, `ui/labels.rs`, `ui/rail.rs`, `ui/hud.rs`, `ui/shell.rs`, `ui/mod.rs`): caricati a runtime `bahnschrift.ttf` (Proportional) e `framd.ttf`/`segoeuib.ttf` (`FONT_FAMILY_UI_BOLD`) con guardia Frame-1 `resolved_carto_family` + `request_repaint()` contro panic su bind iniziale; scala testi aumentata globalmente (`Small 12.5`, `Body 14.5`, `Button 14.0`, `Heading 23.0`); titolo iniziale `"GEONEXUS 2026"` e nomi dei paesi in rilievo 3D estruso con contorno e luce superiore; rail sinistro ingrandito (`82×62`, icone `22px`, testo `12px` bold); HUD alta `68px` con i 5 KPI centrati e pulsante **`?`** interattivo con guida in italiano semplice (`HudKpi::beginner_guide`, `draw_hud_kpi_guide_card`); drawer ampliato (`clamp(500, 38vw, 600)`).
    - **Capoluoghi declutterati e bandiere rifinite** (`cities.rs`, `ui/labels.rs`, `flags.rs`): `CityAnchor.tier` (1–3) riduce gli stati minori (es. Africa) alla sola capitale visibile a zoom ravvicinato, mantenendo fino a 5 capoluoghi per le potenze principali; sheen satinato 3D, doppio bisello e cantone USA a 50 stelle su tutte le 173 bandiere.
    - **23 nuovi ritratti AI + illustrazioni Guerra/Intelligence/Notizie + News AI** (`native/assets/portraits_rgba/`, `native/assets/art_rgba/`, `artwork.rs`, `economy.rs`, `ui/tabs/war.rs`, `ui/tabs/intelligence.rs`, `ui/tabs/news.rs`): rigenerati tutti i 23 ritratti politici (RGBA 160×160 embedded); aggiunti banner AI per Guerra e Intelligence (`360×120`), miniature AI (`160×90`) per ogni categoria di Notizie e nuova categoria **`Intelligenza Artificiale`** (`"ai"`) con apertura Day-0 e bollettini mensili periodici (`monthly_ai_tech_news`).
    - **Dashboard Ministero dell'Economia e Slot Energetici Regionali (1–10)** (`economy.rs`, `ui/tabs/economy.rs`, `ui/tabs/energy.rs`, `ui/tabs/state.rs`, `ui/plants.rs`, `ui/actions.rs`): Economia con Rating Sovrano (`AAA..CCC`), diagnosi regime macroeconomico e barra Entrate vs Spesa+Interessi; Energia con selezione della regione admin-1 reale, capacità 1–10 slot in base alla regione (`base_region_slots`, `region_max_slots`), potenziamento `+1 Slot ($1.8B · 4 CP)` (`expand_player_region_slot`), costruzione per regione (`build_player_plant_in_region`) e rilevamento regione/slot live nel posizionamento su mappa; Stato, Guerra (barre prontezza/logistica/deterrenza e bandiere) e Intelligence ingranditi.

    - **47 ritratti politici HD PNG (zero duplicati su tutte e 173 le nazioni) + Governo/Dossier/Inspector ingranditi** (`native/assets/portraits_hd/`, `portraits.rs`, `ui/tabs/government.rs`, `ui/tabs/state.rs`, `ui/start.rs`, `ui/inspector/diplomacy.rs`, `ui/shell.rs`): sostituiti i vecchi `.rgba` 160×160 con **47 ritratti studio PNG lossless 512×512** (23 donne + 24 uomini, decodificati on-demand tramite `bevy::image::Image::from_buffer` senza nuove dipendenze Cargo), corretti i 3 mismatch precedenti (`it_energy`, `it_interior`, `pool_f_3`), assegnati **17/17 volti dedicati** a tutti i politici italiani e aggiunto il resolver zero-duplicati `resolve_portrait_in_roster` verificato da test su tutte le 173 nazioni (`0` duplicati, 100% coerenza genere). Ingranditi ritratti e testi in Governo (Premier `118px`, Ministri `94px`, Riserve `78px`, Archivio `82px`, Nomina `76/72px`, Dossier `160px`, tutti i testi da `8.5–11px` portati a `12.5–23px`), Stato (`90px`), Nuova Partita (`82px`), Inspector estero (`78px` + card leader estero) e drawer (`clamp(540, 40vw, 660)`).

    - **Fix bug gameplay/UI, ottimizzazione FPS, Satellite ISS puro, mappa italiana e 63 ritratti HD anti-sgranatura (2026-12-26, post-`3754cc5`, working tree non committato)**:
      - **63 ritratti HD + anti-sgranatura Lanczos-2 + zero duplicati tra capi di governo** (`portraits.rs`, `ui/tabs/government.rs`, `native/assets/portraits_hd/`): rigenerata `it_premier.png` in 768×768 con occhi simmetrici corretti; aggiunti 16 nuovi ritratti HD 512×512 per leader reali (`tr_president`, `tm_president`, `kg_president`, `kz_president`, `ua_president`, `by_president`, `ro_president`, `bg_president`, `bo_president`, `py_president`, `ec_president`, `ve_president`, `es_pm`, `br_president`, `ar_president`, `pl_pm`); aggiunta cache mip pre-filtrata con **Lanczos-2 separabile** (`downsample_rgba_lanczos2`, `texture_for_size` su bucket `96..768px`) per eliminare il rumore di sottocampionamento bilineare; rimosso `start = 0` su `HeadOfGovernment`, bloccati i 20 leader flagship sulla sola nazione d'origine e aggiunta cache per-nazione del roster (`resolve_portrait_in_roster_cached`). Verificato con test che Turchia/Turkmenistan/Kirghizistan/Kazakistan, Russia/Ucraina/Bielorussia/Romania/Bulgaria/Polonia e Bolivia/Paraguay/Ecuador/Venezuela/Brasile/Argentina hanno 100% volti distinti e zero leak esteri.
      - **Mappa 2D italiana, oro-champagne 3D, bagliore costiero smorzato, città ridisegnate, Satellite ISS puro** (`ui/labels.rs`, `map.rs`, `countries.rs`, `picking.rs`, `ui/shell.rs`): nomi paesi tradotti in italiano (`hoi4_country_label`) con stile 3D oro-champagne caldo (single-shaping + cache `labels_by_iso_cached` / `label_candidates_cached`), rimosso il bagliore ciano acceso sulle coste (es. Libia/Tunisia), ridisegnati i marker città (losanga dorata per capitali + pin avorio-argento con pill scuro e font geometrico bold), e modalità `Satellite` resa **ISS puro** (`GEOGRAPHIC_FILL_ALPHA = 0.0` su Mappa 2D e Globo 3D, legenda e selettore `COLORI` nascosti, leggero highlight traslucido in hover/selezione).
      - **Ottimizzazione FPS hot-path** (`view.rs`, `theme.rs`, `picking.rs`, `ui/labels.rs`, `ui/shell.rs`, `ui/tabs/war.rs`, `ui/tabs/energy.rs`, `ui/tabs/world.rs`, `portraits.rs`): guardia `Changed<Visibility>` in `sync_view_visibility` (~400 entità/frame), `theme::apply_theme` una-tantum, guardia cursore/camera fermo in `update_hovered_province`, eliminati i deep-clone da 173 `NationEconomy`/frame in Guerra/Energia/Mondo/HUD KPI, single-shaping su etichette nazioni/mari/città con cache ancore/candidati e cache roster ritratti.
      - **Fix bug Economia, Guerra, Energia, Politica e Intelligence** (`ui/tabs/economy.rs`, `ui/tabs/war.rs`, `ui/tabs/energy.rs`, `ui/plants.rs`, `ui/tabs/politics.rs`, `ui/tabs/intelligence.rs`, `artwork.rs`, `native/assets/art_rgba/`): eliminato il rimbalzo layout degli slider Tasse/Spesa sul picco di Laffer (padding/bordi/altezza hint costanti + `draft.set` solo su `response.changed()`); rimosso il branch duplicato non cliccabile in `war_choice_button` (niente più doppie `Prontezza`/`Aria`/`Mare`); `Costruisci` in Energia entra sempre nella selezione interattiva con **pill cliccabili `used/max` su tutte le regioni della nazione sulla mappa**; aggiunte 5 illustrazioni AI (`pol_banner`, `pol_rally`, `pol_tv`, `pol_social`, `pol_parliament`) e testi ingranditi in Politica (Aula, Leggi, Gruppi Sociali, Campagna); aggiunte spiegazioni chiare in italiano su Budget Operativo, Postura di Controspionaggio (`Passiva`/`Vigilante`/`Allerta`), Rastrella, Recluta e Operazioni Coperte in Intelligence con font ingranditi.

    - **Etichette globo 3D incollate alla superficie & culling emisfero frontale (2026-12-27, post-`d5e3369`)**:
      - **Culling basato sulla normale reale della superficie** (`ui/labels.rs::globe_surface_facing`, `globe_limb_alpha`, `globe_feature_limb_alpha`): sostituita la soglia statica `dot <= 0.22` (che lasciava visibili paesi oltre/sul bordo dell'orizzonte come Canada, Stati Uniti e Cina guardando l'Europa) con l'incidenza reale $\hat{n}\cdot\text{normalize}(C-P)$ (`0.0` all'orizzonte, fade smoothstep tra `0.54..0.72` per nazioni e `0.48..0.66` per mari/città). Guardando l'Europa sono visibili solo Europa e vicini; ruotando verso Americhe o Asia appaiono dolcemente solo i paesi di quella faccia.
      - **Testo curvato e incollato all'arco geodetico 3D** (`globe_tangent_frame`, `sphere_arc_point`, `paint_nation_label_globe_curved`): orientamento calcolato sulla tangente 3D proiettata del globo e posizionamento carattere-per-carattere lungo l'arco di cerchio massimo per le nazioni estese, con ritiro automatico degli estremi vicino al bordo.
      - **Zero lag di 1 frame in rotazione/pan** (`camera.rs::sync_camera_mode`, `orbit_camera`): `GlobalTransform` aggiornato sincronamente con `Transform` prima di `EguiPrimaryContextPass`.

Gate Rust eseguiti in `native/` il 2026-12-27:

- `cargo fmt --check` → exit 0
- `cargo clippy --all-targets -- -D warnings` → exit 0 (0 warning)
- `cargo test` → **387 passed, 0 failed, 0 ignored** (inclusi `globe_tangent_frame` ortonormale + derivate, visibilità Europa vs Canada/USA/Cina/Brasile e rotazione su Americhe/Asia, 63 PNG HD, Lanczos-2, 14 artwork AI e zero-duplicati su 173 nazioni)
- `cargo build --release --locked` → exit 0 (`native/target/release/geonexus-native.exe`, 168.883.200 byte / 161,06 MB, asset embedded; collegamento Desktop verificato)
- Smoke-avvio live EXE release (6 s, `RUST_BACKTRACE=1`): finestra `GeoNexus - Italy` aperta regolarmente (`ExitedEarly6s=False`), zero errori o panic su `stderr`.
- Nessuna modifica al TypeScript congelato (`src/`, `electron/`, `package*.json`)
  né a `native/Cargo.toml`/`native/Cargo.lock`.

**Non verificati a schermo**: resa visiva in rotazione continua del globo 3D,
FPS reali in partita, nitidezza percepita dei ritratti, interazione diretta UI
e audio dal vivo restano a verifica manuale; nessuna issue è dichiarata "fatta".

### Giro 2026-12-25 — Polish UI/Globo/Mappa `#52`, `#53`, `#54` (prossima release)

Sul branch `feat/52-53-54-polish-release` (base `main`/`upstream/main` `b8d61fa`),
solo motore Rust (`native/`):

- **Prerequisito**: `main` upstream non compilava (merge `d440146` aveva perso
  `GlobePresentationAssets`, gli import di `GlobePresentation`/`VertexAttributeValues`
  e la registrazione di `sync_globe_presentation`); ripristinati in `globe.rs`,
  `countries.rs`, `game.rs` (commit `b0bcaf4`; lo smoke-avvio release ha poi
  trovato anche il mancante `init_resource::<GlobePresentation>()` in
  `GlobePlugin`, aggiunto subito dopo: senza, panic a runtime nei sistemi
  `sync_globe_presentation`/`recolor_nations_by_mode`). Nessun toggle dock per
  Politica/Geografica esiste ancora in UI: `label()`/`ALL` restano API
  `#[allow(dead_code)]`.
- **`#52` (stati bottoni egui)**: focus ring ottone in `theme::paint_button`
  per tutti i bottoni themed; stati pressed+focus su rail flottante, pulsanti
  velocità HUD e toggle Mappa/Globo 3D; i 6 `ui.button()` grezzi di Stato e
  Governo (Dossier) ora usano `theme::button` Secondary/Small.
- **`#53` (globo 3D)**: alphas dei due rims atmosferici interpolati sulla
  distanza camera (`atmosphere_alphas_at_distance`: 0.38/0.07 a dist 3.2 →
  0.65/0.16 a dist ≥6.0, applicati da `sync_atmosphere_alphas`); Blue Marble
  caricato con sampler Repeat in U (niente più texel di bordo stirato alla
  cucitura) e grain procedurale oceanico periodico (`sea_grain`); marker
  centrali ingranditi in hover (×1.35) e tooltip con popolazione della
  nazione proprietaria (anche nel tooltip nazione).
- **`#54` (mappa 2D)**: fade progressivo delle etichette provincia allo zoom
  ravvicinato (`province_label_fade` 1.0→0.45 tra altezze orto 120→40, con
  gerarchia alfa effettivo sotto le nazioni verificata da test); campioni
  discreti della legenda Politica etichettati (Italia/USA/Cina/Russia, colori
  reali invariati). Legenda a gradiente/discreta, declutter e picking
  provincia invariati.

Gate Rust in `native/` sul branch (2026-12-25):

- `cargo fmt --check` → exit 0
- `cargo clippy --all-targets -- -D warnings` → exit 0 (0 warning)
- `cargo test` → **377 passed, 0 failed** (373 baseline di `main` + 4 nuovi:
  fade province, alphas atmosfera, `sea_grain` periodico, scala marker hover;
  il conteggio include il test tooltip aggiornato con la popolazione)

**Non verificati a schermo**: polish visivo di bottoni/rail/HUD,
resa atmosfera alla cucitura e ai vari zoom, fade province in gameplay;
nessuna issue (`#52`, `#53`, `#54`) è dichiarata "fatta".

### Giro 2026-12-25 (P3) — Bilanciamento Economia/Energia + Issue `#38`, `#37`, `#36`

Sopra `895151b`, implementati sul motore nativo Rust (`native/`):

- **Bilanciamento Economia & Energia**:
  - **Manovra unificata Tasse + Spesa** (`economy.rs::TaxManeuverDraft`, `confirm_tax_maneuver`, `ui/tabs/economy.rs`): anche le 7 voci di spesa pubblica passano dalla bozza di manovra con costo in CP, anteprima saldo/consenso e conferma atomica (chiuso l'exploit dei tagli spesa a 0 CP); il consenso della manovra si applica sui `social_groups` così sopravvive a `settle_month`; contraccolpo immediato `#42`/austerità su aliquote oltre Laffer, rialzi bruschi o tagli sociali pesanti; `draft.clear()` garantito su avvio partita, caricamento e ritorno al menu.
  - **Carico base vs Intermittenti** (`economy.rs::intermittent_grid_penalty`, `ui/tabs/energy.rs`): oltre il 60% di solare+eolico (72% con `green_grid_act` o ricerca Smart Grid) la rete subisce derating di stabilità e sovrapprezzo di bilanciamento, valorizzando Nucleare SMR/Idro/Gas rispetto allo spam solare.
- **`#38` (Posta in gioco & ritmo macro)**:
  - **3 Promesse di Legislatura** (`mandate.rs::LegislaturePromise`, `preview_opening_promises`, `evaluate_live`) attive e tracciate live sia in `Governo Subito` sia all'Opposizione, legate a `CampaignState.credibility` e sondaggi, visibili nel Dossier iniziale (`ui/start.rs`) e in Overview (`ui/tabs/state.rs`).
  - **Crisi di Governo reale → Opposizione giocabile** (`mandate::acknowledge_with_transition`, `politics::form_caretaker_opposition_government`) e **Crisi del Debito / Commissariamento** a 3 scelte dure (`DebtCrisisChoice`: Troika, Ristrutturazione Debito, Patrimoniale Straordinaria) nella modale di esito (`ui/crisis.rs`).
  - **Dipendenza energetica reale dai partner** (`economy.rs::compute_partner_energy_reliability` in `treaty_mods_with`/`recalculate` + indicatore in `ui/tabs/energy.rs`): fornitori in guerra, sotto pesanti sanzioni energetiche o instabili (<45%) riducono la copertura import e alzano carenze e bollette.
  - **Rapporto Trimestrale opzionale** ogni 90 giorni (`MandateState.pending_quarterly_report`, `GameSettings.show_quarterly_briefing` con default `true`, toggle in `modals.rs`, modale riepilogativa in `ui/crisis.rs` che mette in pausa il clock finché aperta).
- **`#37` (Parlamento dinamico)**:
  - **Iter parlamentare 15–30 giorni** (`laws.rs::ActiveBill`, `introduce_bill`, `tick_active_bill` in `advance_world`), con progresso giornaliero e voto finale non istantaneo.
  - **Franchi tiratori / indecisi** (`laws.rs::apply_franchi_tiratori`): su margini stretti un seed deterministico può ribaltare il voto in Aula.
  - **Negoziazione con singoli partiti** (`laws.rs::party_negotiation_offers`, `negotiate_party_on_bill`, UI in `ui/tabs/politics.rs`): controproposte concrete (CP + tesoreria) fino a 3 partiti durante il dibattito.
  - **Coesione di Coalizione** (`NationEconomy.coalition_cohesion`, default 78%, `#[serde(default)]`): leggi ostili agli alleati erodono la coesione; sotto il 30% scattano instabilità e dimissioni di un ministro; sotto 20%/10% alimenta `mandate::evaluate`.
  - **Abrogazione leggi** (`laws.rs::repeal_law` + pulsante `Abroga` in `ui/tabs/politics.rs`).
- **`#36` (Trade-off reali su Decreti, Vertici e scarsità CP)**:
  - **Scarsità CP** (`economy.rs::monthly_political_capital_gain` in `settle_month`): rigenerazione ricalibrata (~5–6 CP/mese per l'Italia invece di ~11) per imporre priorità trimestrali tra leggi, manovra, decreti e vertici.
  - **Compromessi su tutti i 4 Decreti di Gabinetto** (`politicians.rs::DirectiveMeta.tradeoff_summary`, `cabinet.rs::execute_cabinet_directive`, box ambra visibile prima del click in `ui/tabs/government.rs`): Consiglio (-2 Ceto Medio/Giovani, +6 Coesione), Fast-Track Energia (-5.5 Ambientalisti, -3 Agricoltori, +2 Tensioni), Audit Anti-Corruzione (-6 Lealtà a ministri <72 integrità e scandalo interno se <55), Discorso alla Nazione (effetto boomerang -2.5% consenso / +3 tensioni se consenso <45% o scandalo aperto).
  - **Contropartite sui 6 Vertici Bilaterali** (`diplomacy.rs::SummitTrackMeta.tradeoff_preview`, `hold_summit_inner`, UI in `ui/inspector/mod.rs`), es. taglio dazi -1 pp / Agricoltori -2 su Economia, co-finanziamento -$0.6B / Ambientalisti -1.5 su Energia, impegno +0.2% Spesa Difesa se <2% su Difesa, attrito -4 relazioni con rivale su Intelligence.
- **Compatibilità salvataggi**: tutti i nuovi campi usano `#[serde(default)]` con test old-save + roundtrip dedicato (`save.rs::old_save_without_p3_fields_defaults_and_roundtrips`).

Gate Rust eseguiti in `native/` il 2026-12-25:

- `cargo fmt --check` → exit 0
- `cargo clippy --all-targets -- -D warnings` → exit 0 (0 warning)
- `cargo test` → **352 passed, 0 failed** (0 ignored)
- `cargo build --release --locked` → exit 0 (`native/target/release/geonexus-native.exe`, asset embedded, collegamento Desktop `GeoNexus 2026.lnk`)

**Non verificati a schermo**: prova visiva/uditiva e gameplay live di tutte le nuove meccaniche P3 e del bilanciamento; nessuna issue (`#36`, `#37`, `#38`) è dichiarata "fatta".

### Giro 2026-12-25 — Issue `#42`, `#5`, `#6`, `#8`, `#9`, `#10`, `#22` + Orologio a 24 ore

Sopra `origin/main` (`a768268`, con PR `#44`–`#48` già integrate per `#11`, `#13`, `#28`, `#30`, `#32`), implementati e verificati:

- **`#42` (Curva di Laffer a campana & tasse estreme)**: `economy.rs::laffer_rate` decresce oltre il picco su tutte e 5 le imposte (`income 40`, `corporate 32`, `vat 24`, `tariffs 22`, `wealth 8`); penalità macro (`extreme_tax_growth_drag`, disoccupazione), reazione sociale estesa a Pensionati/Giovani/Imprese, contraccolpo immediato su stangate in `nudge_player_tax`, spinta nei sondaggi per l'opposizione; deviazione intenzionale dalla formula lineare web annotata nei test.
- **`#5` (Alleanza)**: `ForeignAction::Alliance` emette `NewsDraft` (`diplomacy`/`info`) e copre tutti i gate di rifiuto/successo con test dedicato.
- **`#6` (Rappresaglia IA a sanzioni)**: `IntelState::pending_sanction_retaliation` + `economy.rs::run_major_ai` applicano controsanzioni reciproche, calo relazioni (-15), taglio partner e news `warning` sulle sanzioni imposte dal giocatore e bloccano nuovi accordi commerciali IA nello stesso mese con major amiche del bersaglio.
- **`#8` (Alleati in guerra)**: ingresso deterministico fino a 2 co-belligeranti alleati del difensore su `DeclareWar` (`WarFront.allies` con `#[serde(default)]`, bonus difensivo `cobelligerent_defense_bonus`, taglio trattati/relazioni, news dedicata e visualizzazione in `ui/tabs/war.rs`).
- **`#9` (Rapporto Intelligence dal pannello Governo)**: `cabinet::intelligence_report` (8 CP, cooldown 45 gg tracciato in `last_cabinet_action_day`, bloccato all'opposizione, 3 fasce di qualità legate a competenza ministro Intelligence e `Spymaster`) + card dedicata in `ui/tabs/government.rs`.
- **`#10` (Ricerca selettiva)**: `NationEconomy::active_research` (`#[serde(default)]`) + selettore nel tab Economia → Spesa (`ui/tabs/economy.rs`); solo il programma attivo accumula punti ogni mese con passaggio automatico al completamento (deviazione intenzionale dal web annotata nei test).
- **`#22` (Pool nomi rumeno)**: `CultureKey::Romania` / `politician_pools::ROMANIA` (17 culture) + aggiornamento dei 15 politici seed Romania (`642`) in `native/assets/world_2026.json` con nomi e città rumene autentiche.
- **Orologio orario 24h & velocità realistiche**: `ClockSpeed.hour` (`00:00`–`23:00` → nuovo giorno) e `advance_clock_hours` in `game.rs`, mostrato nella barra HUD (`ui/hud.rs`) con ritmo `1x = 0.30s/ora (7.2s/g)`, `2x = 0.15s/ora (3.6s/g)`, `4x = 0.075s/ora (1.8s/g)`, `8x = 0.035s/ora (0.84s/g)`.

Gate Rust eseguiti in `native/` il 2026-12-25:

- `cargo fmt --check` → exit 0
- `cargo clippy --all-targets -- -D warnings` → exit 0 (0 warning)
- `cargo test` → **342 passed, 0 failed** (0 ignored)
- `cargo build --release --locked` → exit 0 (`native/target/release/geonexus-native.exe`, asset embedded, collegamento Desktop verificato)
- Nessuna modifica al TypeScript congelato, a `Cargo.toml`/`Cargo.lock` o agli asset agenti (Python non installato localmente, quindi `validate-agent-assets.py` non eseguito ma asset intatti).

**Non verificati a schermo**: prova visiva/uditiva e gameplay live di tutte le modifiche e dell'orologio orario; nessuna issue è dichiarata "fatta".

### Giro precedente 2026-12-24 (Blocco 5)

Gate Rust in `native/`, eseguiti il 2026-12-24 sul working tree finale:

- `cargo fmt --check` → exit 0
- `cargo clippy --all-targets -- -D warnings` → exit 0
- `cargo test` → 304 passed, 0 failed
- `cargo build --release --locked` → exit 0 (`geonexus-native.exe`, asset embedded)
- `cargo deny check` (cargo-deny 0.22.3) → `advisories ok, bans ok, licenses ok, sources ok`
- `python scripts/validate-agent-assets.py` → `Agent assets OK: 6 skills, 5 rules, 2 manifests, AGENTS.md`
- YAML di Dependabot e workflow parseato con PyYAML: OK; link relativi dei nuovi
  documenti verificati: OK (25 file).

Verifica runtime del lead sul checkpoint e5deb6b (EXE release, 1920x1080): avvio
partita, HUD e popover,
pausa/pill `IN PAUSA`/velocità, ticker, tab Stato/Governo/Economia/Energia/Politica/
Mondo/Guerra/Intelligence/Notizie, Dossier modale, inspector estero, Negoziatore
Trattati (tabs Trattati/Storico), modale Pausa, crisi con scelta cliccabile. Fix
applicati dopo la verifica: rail tagliato, ordine velocità HUD, backdrop modali che
poteva finire sopra la finestra bloccandone i pulsanti.
**Non verificati a schermo**: giudizio visivo complessivo, tutti i casi
limite e verifica uditiva su device reale della nuova musica/SFX.

## Gate indipendenti del branch rebased — 2026-12-25

Branch `feat/native-visual-upgrade` basato su `e5deb6b`; le modifiche della feature
sono nel working tree e non committate. Ultima verifica indipendente sul branch:

- `cargo fmt --check` → exit 0
- `cargo clippy --all-targets -- -D warnings` → exit 0
- `cargo test` → 325 passed, 0 failed, 0 ignored
- `cargo build --release --locked` → exit 0; EXE release di 140.395.008 byte
- Il verificatore ha trovato nell'EXE i byte esatti del GLB Kenney (106.856 byte)
  e della PNG NASA (15.413.132 byte).

## Limiti noti

- Test headless di rendering/grafica: `native/src/render_headless.rs` verifica che
  componenti rendering (Nation, NationPaint, NationCentroid), colori nazioni,
  mesh bordi ribbon e picking siano costruibili, deterministici e finiti senza
  GPU né display. I test sono unitari sul motore e sulla logica pura.
- Nessun test automatico di rendering visivo/UI/audio: il render graph wgpu,
  FPS, memoria, transizione Globo↔Mappa a schermo, picking visivo e nitidezza
  resta verificato manuale con screenshot.
- Il frontend TypeScript è congelato e non va più esteso; la riforma del reparto
  documentazione sostituisce i vecchi documenti come fonte di verità.
- Le issue GitHub aperte sono state riadattate al motore Rust il 2026-12-25
  (`native/`, base `e5deb6b`); #7 e #12 sono state chiuse perché già risolte nel
  nativo (vedi ROADMAP).
