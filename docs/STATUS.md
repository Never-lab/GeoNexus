# Stato GeoNexus — 2026-12-24

Fotografia del progetto dopo il porting del motore in Rust. Base: `main` a
`de7edab` ("feat(native): restyle menus, buttons and embed real portraits") più il
giro di scheletro repo/documentazione/skill/bot del 2026-12-24. Il codice TypeScript
è congelato e non fa più parte del piano di sviluppo (vedi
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
| Economia e fisco | PIL, crescita, inflazione, disoccupazione, debito/PIL, spread, cassa, bilancio, 6 leve fiscali, spesa pubblica, inflazione/mercato, shock petrolio, clima e siccità, ricerca | `economy.rs` |
| Energia | Riserva energetica, prezzo elettricità, centrali (Gas, Carbone, Solare, Eolico, Idro, Nucleare), dismissione/costruzione | `economy.rs` |
| Politica e istituzioni | Governo/opposizione, leggi e parlamento, gruppi sociali, scioperi, elezioni, campagna, mandato, gabinetto (9 ministeri, 14 tratti, 4 direttive, scandali, tecnocrati, missioni bilaterali), politici e ritratti | `politics.rs`, `laws.rs`, `cabinet.rs`, `campaign.rs`, `mandate.rs`, `politicians.rs`, `politician_pools.rs`, `portraits.rs` |
| Diplomazia e intelligence | 11 azioni diplomatiche, trattati (12 in apertura), alleanze (UE, NATO, G7, BRICS+, ASEAN, MERCOSUR), proposta Federazione Europea, vertici, sanzioni (commercio/finanza/energia), agenzie e operazioni intelligence | `diplomacy.rs`, `foreign.rs`, `intel.rs`, `blocs.rs` |
| Guerra | Fronti attivi (apertura Russia-Ucraina), dichiarazione/pace con costi in Capitale Politico, direttive e priorità rinforzi, briefing tattico, trattati a capitolazione (status quo, riparazioni, occupazione, annessione), difesa alleati dinamica, colore controllore | `war.rs`, `economy.rs`, `countries.rs`, `ui.rs` |
| Mappa e globo | Globo 3D e mappa piatta HOI4 con confini 50m embedded, bordi ribbon, province admin-1, palette HOI4, 6 modi colore (Politica, PIL pro capite, Energia, Debito, Clima, Blocco), etichette, atmosfera Fresnel WGSL, oceano, graticola, stelle, camera orbitale con easing | `countries.rs`, `map.rs`, `globe.rs`, `camera.rs`, `picking.rs`, `view.rs`, `globe.rs`, `shaders/atmosphere.wgsl` |
| Mare e rotte | Rotte marittime A* su griglia terra/mare 0.5°, navi mercantili e aerei come sagome 3D lungo le rotte, archi rotta trade/energia/guerra | `sea.rs`, `ships.rs`, `planes.rs`, `routes.rs`, `icon_mesh.rs` |
| Shell e UI | HUD 58px con chip e clock continuo (Pausa/1x/2x/4x/8x), rail 9 tab, drawer, inspector estero, ticker notizie, toast, tooltip, dock mappa, modali Pausa/Impostazioni/Salva-Carica/Crisi-Esito, schermata iniziale, tema war-room | `ui.rs`, `theme.rs`, `modals.rs`, `overlay.rs`, `icons.rs` |
| Audio | Musica procedurale e SFX generati in PCM 48 kHz in memoria (nessun file audio, nessuna dipendenza) | `audio.rs` |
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

Dettaglio concetto-per-concetto e residui dichiarati:
[TRACK-MIGRAZIONE-NATIVA.md](TRACK-MIGRAZIONE-NATIVA.md).

**In attesa di Nicholas:** la verifica visiva e uditiva a schermo delle funzioni
portate (pannelli, mappa/globo, modali, audio) e la dichiarazione "fatto". Il codice
non la dichiara al posto suo.

## UI e rifiniture

- Restyle UI e ritratti reali (23 JPG 320x320 convertiti in RGBA 160x160 e
  embedded) sono nel commit `de7edab`.
- È stato prodotto un audit UI nativo con difetti e polish residui:
  `docs/track/ui-audit-2026-12-24.md` (analisi statica, non verifica runtime).
- Lista di lavori aperti e priorità: [ROADMAP.md](ROADMAP.md).

## Blocco 5 — allineamento verso il web `573eaa5` (checkpoint 2026-12-24)

Nel commit del 2026-12-24 confluiscono anche le lavorazioni parallele presenti nel
working tree, ferme a un checkpoint verde (263 test): snapshot Day-0 sincronizzato
per apertura/player/ruolo (`opening_snapshot`, `opening_nation_for`, `opening_news`),
breakdown KPI e soglie Laffer pubbliche, fattori di voto, meta vertici, trattati
unificati, news strutturate, conferme a due passi in Salva/Impostazioni, token HUD
nel tema, musica procedurale 96 s (base + tensione) e test annessi.

L'inventario completo (50 concetti, 27 gap P0/P1/P2) è in
`docs/track/blocco5-573eaa5-inventario.md`. **Non è dichiarato finito**: il
collegamento alle UI di HUD/Overview/Parlamento e la verifica visiva/uditiva restano
lavoro successivo, e i tipi KPI non ancora usati dalla UI sono marcati come tali.

## Build, release e dipendenze

- Dipendenze Cargo dirette: tutte già alla latest stable al 2026-12-24
  (`bevy 0.20.1`, `bevy_egui 0.43.2`, `geo 0.34.0`, `geojson 1.0.0`,
  `serde 1.0.230`, `serde_json 1.0.157`); `Cargo.lock` committato.
  Dettaglio e politica in [DEPENDENCIES.md](DEPENDENCIES.md).
- Asset pesanti (`world_2026.json`, `admin1.json`, `world_countries.geojson`) e
  ritratti sono ora inclusi nel binario con `include_str!` / `include_bytes!`: l'EXE
  release è autonomo, senza cartella `assets`.
- In build release i file scrivibili (`saves/`, `_userdata/`) stanno accanto all'EXE
  (portable); in sviluppo restano in `native/saves` e `native/_userdata`.
- CI: `.github/workflows/native.yml` (fmt, clippy, test, build release, cargo-deny,
  validazione risorse agenti). Release nativa: `.github/workflows/native-release.yml`.
  La vecchia workflow Electron (`build-windows.yml`) resta solo finché la release
  nativa non la sostituisce (vedi LEGACY-TYPESCRIPT).
- Manutenzione dipendenze: `.github/dependabot.yml` (Cargo settimanale, GitHub
  Actions mensile); nessun bot npm sul codice congelato.

## Verifiche eseguite in questa sessione

Gate Rust in `native/`, eseguiti il 2026-12-24 sul working tree committato:

- `cargo fmt --check` → exit 0
- `cargo clippy --all-targets -- -D warnings` → exit 0
- `cargo test` → 263 passed, 0 failed
- `cargo build --release --locked` → exit 0 (`geonexus-native.exe`, ~121 MB con
  asset embedded)
- `cargo deny check` (cargo-deny 0.22.3) → `advisories ok, bans ok, licenses ok, sources ok`
- `python scripts/validate-agent-assets.py` → `Agent assets OK: 6 skills, 5 rules, 2 manifests, AGENTS.md`
- YAML di Dependabot e workflow parseato con PyYAML: OK; link relativi dei nuovi
  documenti verificati: OK (25 file).

Non eseguiti in questa sessione: avvio runtime dell'EXE, verifica visiva, verifica
uditiva su device reale. Nel corso della sessione altri agenti hanno lavorato in
parallelo su `native/src/` (Blocco 5 e polish UI/audio); le loro modifiche sono state
incluse nel commit perché il tree era verde ai gate sopra, ma non costituiscono
verifica visiva né dichiarazione "fatto".

## Limiti noti

- Nessun test automatico di UI, rendering o audio: i test sono unitari sul motore e
  sulla logica pura; la verifica grafica è manuale con screenshot.
- Il frontend TypeScript è congelato e non va più esteso; la riforma del reparto
  documentazione sostituisce i vecchi documenti come fonte di verità.
- Alcune issue GitHub aperte sono scritte per il vecchio stack TypeScript: vanno
  rivalutate sul motore nativo o chiuse (vedi ROADMAP).
