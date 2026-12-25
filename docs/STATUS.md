# Stato GeoNexus — 2026-12-25

Fotografia del progetto sul motore Rust nativo. Base: `main` a `895151b` (con
PR #44–#48 + `#42`, `#5`, `#6`, `#8`, `#9`, `#10`, `#22` e orologio 24h) più
bilanciamento economia/energia (manovra unificata tasse+spesa e vincolo carico
base/intermittenti) e le issue P3 `#38`, `#37`, `#36`. Il codice TypeScript è
congelato e non fa più parte del piano di sviluppo (vedi
[LEGACY-TYPESCRIPT.md](LEGACY-TYPESCRIPT.md)).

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
| Economia e fisco | PIL, crescita, inflazione, disoccupazione, debito/PIL, spread, cassa, bilancio, 6 leve fiscali + 7 voci di spesa unificate nella **Manovra di Bilancio** (`TaxManeuverDraft`/`confirm_tax_maneuver` con consenso persistito nei gruppi sociali e shock `#42`/austerità), curva di Laffer a campana (`#42`), **ricerca selettiva su 3 programmi** (`active_research`, `#10`), **rigenerazione CP ricalibrata** (`monthly_political_capital_gain`, `#36`), inflazione/mercato, shock petrolio, clima e siccità, **rappresaglia IA a sanzioni** (`#6`); snapshot Day-0 sincronizzato con news e breakdown KPI per HUD (`compute_nation_breakdowns`) | `economy.rs` |
| Energia | Riserva energetica, **bilanciamento carico base vs intermittenti** (`intermittent_grid_penalty` sopra 60%/72% con accumuli), **affidabilità reale dei fornitori energetici** (`compute_partner_energy_reliability`, `#38`), prezzo elettricità, centrali (Gas, Carbone, Solare, Eolico, Idro, Nucleare), dismissione/costruzione, UI KPI/mix/card impianti | `economy.rs` |
| Politica e istituzioni | Governo/opposizione, **Parlamento dinamico** (`#37`: iter 15–30 gg `ActiveBill`, franchi tiratori su margini stretti, negoziazione con singoli partiti, **Coesione di Coalizione** con rischio dimissioni/crisi, **abrogazione leggi** `repeal_law`), gruppi sociali, scioperi, elezioni, campagna, azioni parlamentari di opposizione (incluso Ostruzionismo), **Promesse di Legislatura (3)** anche in Governo Subito, **caduta governo → Opposizione giocabile**, **Crisi del Debito/Commissariamento** a 3 scelte e **Rapporto Trimestrale** opzionale (`#38`), gabinetto (9 ministeri, 14 tratti, 4 direttive con **trade-off reali** `#36`, Rapporto Intelligence estero `#9`, scandali, tecnocrati), politici e ritratti su 17 culture (pool rumeno `#22`) | `politics.rs`, `laws.rs`, `cabinet.rs`, `campaign.rs`, `mandate.rs`, `politicians.rs`, `politician_pools.rs`, `portraits.rs` |
| Diplomazia e intelligence | 11 azioni diplomatiche (alleanza con news e test `#5`), 12 trattati in apertura + negoziazione (valutazione probabilità/fattori, proponi, rinnova, revoca), vertici ufficiali su 6 track con cooldown, **contropartite/condizioni reali** (`#36`) e storico (`exchange_log`), alleanze (UE, NATO, G7, BRICS+, ASEAN, MERCOSUR), proposta Federazione Europea, sanzioni (commercio/finanza/energia) con rappresaglia IA (`#6`), agenzie e operazioni intelligence | `diplomacy.rs`, `foreign.rs`, `intel.rs`, `blocs.rs` |
| Guerra | Fronti attivi (apertura Russia-Ucraina), difesa in pace (`#32`), dichiarazione/pace con costi in Capitale Politico, **co-belligeranti alleati** (`WarFront.allies`, `#8`), direttive e priorità rinforzi, briefing tattico, trattati a capitolazione (status quo, riparazioni, occupazione, annessione), difesa alleati dinamica, colore controllore | `war.rs`, `foreign.rs`, `economy.rs`, `countries.rs`, `ui/` |
| Mappa e globo | Globo 3D e mappa piatta HOI4 con confini 50m embedded, bordi ribbon, province admin-1, palette HOI4, 6 modi colore (Politica, PIL pro capite, Energia, Debito, Clima, Blocco), etichette con budget/declutter, atmosfera Fresnel WGSL a doppio rim, oceano e rilievi procedurali equirettangolari, marker 3D centrali con tooltip e toggle, legenda contestuale vista, graticola, stelle, camera orbitale con easing | `countries.rs`, `map.rs`, `globe.rs`, `camera.rs`, `picking.rs`, `view.rs`, `shaders/atmosphere.wgsl` |
| Mare e rotte | Rotte marittime A* su griglia terra/mare 0.5°, navi mercantili e aerei come sagome 3D lungo le rotte, archi rotta trade/energia/guerra | `sea.rs`, `ships.rs`, `planes.rs`, `routes.rs`, `icon_mesh.rs` |
| Shell e UI | HUD 58px con 5 KPI cliccabili (breakdown in popover), data con pill `IN PAUSA`, clock Pausa/1x/2x/4x/8x con `selected-paused`, rail flottante a icone con scroll e badge, drawer flottante `clamp(460,34vw,540)`, inspector estero flottante con Negoziatore Trattati/Vertici/Storico, ticker full-width a 5 news cliccabili, tab Notizie a card+filtri, Overview con strip KPI e catena causa-effetto, tooltip clampato, modali theme (Pausa/Impostazioni/Salva-Carica/Crisi-Esito/Dossier/Nomina) con backdrop corretto, schermata iniziale a due viste | `ui/`, `theme.rs`, `modals.rs`, `overlay.rs`, `icons.rs` |
| Audio | Musica procedurale in PCM 48 kHz in memoria: 2 stem di 96 s (80 BPM) — base a 4 sezioni su progressione Dm–Bb–F–C–Gm–Dm–Bb–A e stem di tensione attivato da guerra/crisi con crossfade — più SFX UI/allerta invariati; nessun file audio, nessuna dipendenza | `audio.rs` |
| Salvataggi e impostazioni | Save multi-slot validati in JSON; in sviluppo in `native/saves/` e `native/_userdata/`, nella build release accanto all'EXE; migrazione del vecchio slot singolo | `save.rs`, `settings.rs`, `overlay.rs` |

## Blocchi di porting

I quattro blocchi richiesti sono implementati e passati in code review del lead il
2026-12-24 (esito PASS, con fix minori applicati e riverificati):

| Blocco | Contenuto | Review |
|---|---|---|
| 1 | Comando di Guerra e Capitolazione | PASS con 2 fix |
| 2 | Governo, Gabinetto e Missioni Ministeriali | PASS |
| 3 | Diplomazia 1.1.0, Parlamento ed Economia in UI | PASS con 2 fix |
| 4 | Shell di partita, Salvataggi, Audio e Comandi | PASS con 1 fix |
| 5 | Allineamento web `573eaa5` (Day-0, KPI/Laffer/voti, flussi), audit UI pass A/B/C1/C2, negoziazione trattati + vertici/storico, musica a due stem, fix runtime | implementato; checkpoint storico `e5deb6b`: 304 test; branch feature rebased nel complesso: 325 test nei gate indipendenti più recenti; verifica visiva/uditiva di Nicholas in attesa |

Dettaglio concetto-per-concetto e residui dichiarati:
[TRACK-MIGRAZIONE-NATIVA.md](TRACK-MIGRAZIONE-NATIVA.md).

**In attesa di Nicholas:** verifica visiva/uditiva e dichiarazione "fatto". Sul
branch dell'upgrade visuale non sono stati verificati a schermo o a runtime da
Nicholas la resa GUI, il passaggio Globo↔Mappa (incluso l'isolamento della texture),
l'orientamento/cucitura Blue Marble, il picking, gli FPS o la memoria. I gate Rust
non sostituiscono questi controlli manuali; resta in attesa anche la verifica dei
pannelli, delle modali e dell'audio del porting.

## UI e rifiniture

- Restyle UI e ritratti reali (23 JPG 320x320 convertiti in RGBA 160x160 e
  embedded) sono nel commit `de7edab`.
- **Issue #28 (mappa 2D)**: legenda dock con campioni discreti/gradiente dagli
  stop reali di `countries.rs`, gerarchia etichette nazione/province e fade
  progressivo allo zoom ravvicinato implementati sul branch
  `feat/issue-28-mappa-2d`; in attesa di verifica visiva di Nicholas (non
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
  e screenshot di Nicholas in attesa.
- Lista di lavori aperti e priorità: [ROADMAP.md](ROADMAP.md).
- UI nativa modulare (issue #13): il monolite `ui.rs` è stato diviso in
  `native/src/ui/` (`mod.rs`, `shell.rs`, `start.rs`, `hud.rs`, `inspector/`,
  `tabs/` per tab, `actions.rs`, `clock.rs`, `tests.rs`) senza cambiare
  comportamento né API pubblica; gate verdi (333 test). La verifica visiva a
  schermo resta manuale di Nicholas.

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
  "fatto"**: la verifica visiva e uditiva resta a Nicholas.

## Issue #32 - Difesa in pace, Manovra economica e stinger audio

Implementata sul branch `feat/issue-32-sistemi-profondita` (worktree issue-32,
base `8e37663`), **in attesa della verifica visiva/uditiva di Nicholas**:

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
  verifica runtime a schermo e audio su device reale resta di Nicholas.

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

**Non verificati a schermo da Nicholas**: polish visivo di bottoni/rail/HUD,
resa atmosfera alla cucitura e ai vari zoom, fade province in gameplay;
nessuna issue (`#52`, `#53`, `#54`) è dichiarata "fatta" al posto di Nicholas.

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

**Non verificati a schermo da Nicholas**: prova visiva/uditiva e gameplay live di tutte le nuove meccaniche P3 e del bilanciamento; nessuna issue (`#36`, `#37`, `#38`) è dichiarata "fatta" al posto di Nicholas.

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

**Non verificati a schermo da Nicholas**: prova visiva/uditiva e gameplay live di tutte le modifiche e dell'orologio orario; nessuna issue è dichiarata "fatta" al posto di Nicholas.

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
**Non verificati a schermo da Nicholas**: giudizio visivo complessivo, tutti i casi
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

- Nessun test automatico di UI, rendering o audio: i test sono unitari sul motore e
  sulla logica pura; la verifica grafica è manuale con screenshot.
- Il frontend TypeScript è congelato e non va più esteso; la riforma del reparto
  documentazione sostituisce i vecchi documenti come fonte di verità.
- Le issue GitHub aperte sono state riadattate al motore Rust il 2026-12-25
  (`native/`, base `e5deb6b`); #7 e #12 sono state chiuse perché già risolte nel
  nativo (vedi ROADMAP).
