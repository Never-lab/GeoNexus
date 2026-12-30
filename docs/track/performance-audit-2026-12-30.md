# Audit prestazioni e memoria — 2026-12-30

Base: `upstream/main` a `4f802f0` (worktree temporaneo detached). Tipo di analisi:
**statica sul codice** piu confronto con le misure storiche dichiarate in
`docs/STATUS.md` e con le issue aperte. Nessuna baseline runtime release e stata
eseguita in questa sessione: FPS, tempi di frame, RAM e tempi di avvio reali restano
da misurare (vedi "Misure mancanti").

Regole e decisione collegate:

- `docs/rules/performance.md` (budget e obblighi per PR);
- `docs/adr/0003-performance-memoria.md` (memoria, streaming, ECS, benchmark).

## Issue aperte al momento dell'audit

61 issue aperte, 0 PR aperte (`andreimariocojocaru/GeoNexus`, inventario salvato in
`C:\Users\nicho\AppData\Local\Temp\opencode\geonexus-open-issues.json`).

### Gia coperte o da integrare (nessun duplicato creato)

| Issue | Tema | Esito |
|---|---|---|
| #105 | Doppio clone delle 173 nazioni per giorno (8,5 ms vs tick 0,25 ms); cita `player_nation` ~14 us | Gia coperta; il clone per frame della UI resta distinto |
| #106 | `MapMode` modificato ogni frame + materiali oceano riscritti | Gia coperta |
| #107 | Codice morto e asset caricati per nulla | Gia coperta |
| #108 | `static PLAYER` fuori dall'ECS | Gia coperta; **commentata** con i cloni UI per frame (`shell.rs:236-250, 349`) |
| #109 | States, SystemSet, `run_if` | Gia coperta; si coordina con #152 e #154 |
| #110 | Blue Marble senza mipmap, non compressa, `RenderAssetUsages` | Gia coperta |
| #111 | Banco di prova Bevy, Tracy, shader WGSL in CI | Gia coperta; e il prerequisito per misurare #151-#155 |
| #112 | Profilo release e feature Bevy | Gia coperta |
| #113 | Funzioni UI lunghe | Gia coperta; si coordina con #154 |
| #104 | Elenco salvataggi bloccante (10 slot, 583 ms; save 3,9-4,8 MB) | Gia coperta |
| #103 | Round-trip salvataggio | Gia coperta |
| #91 | Autosave | Dipende da #104 |
| #101 | RNG per seed | Gia coperta |
| #102 | Calendario mensile | Gia coperta |
| #89, #90 | Feature simulazione (iniziativa IA, ciclo mensile) | Feature, non performance |
| #28, #141 | Legende, temi, etichette, icone mappa | Qualita visiva/leggibilita, non performance |
| #30 | Qualita visiva globo 3D | Qualita visiva, non performance |
| #18 | Blocco funzioni | Ombrello funzioni, non performance |

Fuori perimetro performance: #32, #58, #59, #60, #92, #114-#140, #142-#150
(27 issue di gioco, UI, contenuti e documentazione).

## Nuove issue create

| Issue | Priorita | Problema | Evidenza principale | Impatto stimato |
|---|---|---|---|---|
| #151 | P2 | Coordinate e badge centrali ricalcolati a ogni frame | `globe.rs:1185, 1222, 1241`; `ui/plants.rs:241, 283, 290, 296, 307`; chiamata ogni frame `shell.rs:1152` | Globo + Mappa, nazione giocatore; `format!`/sort/`HashSet`/`plant_infos()` e proiezioni per frame |
| #152 | P2 | Chiavi `String` e allocazioni per frame nei sync 3D | `world3d/infra.rs:254, 439, 619, 1447`; `world3d/military.rs:642, 801, 936`; `ships.rs:167`; `planes.rs:81`; `routes.rs:256` | Tutte le viste: `format!`, `join`, `to_vec`, sort delle 173 nazioni in blackout ogni frame |
| #153 | P3 | Scie e particellari 3D ricreati e distrutti in continuazione | `infra.rs:970, 1014, 1682`; `military.rs:1787, 1827, 1902, 1978, 2906` | 44 lane x 2-4 navi (~100-120 navi) -> ~400 scie/s solo nell'oceano, piu traffico mappa e fronti |
| #154 | P3 | Scheda Mondo: 173 righe ricostruite e ordinate ogni frame | `ui/tabs/world.rs:72, 86, 210, 282, 307`; `ui/shell.rs:236-250, 349` | Solo scheda Mondo aperta + cloni `NationEconomy` per frame |
| #155 | P3 | Avvio: texture PBR 2K e due tracce musicali da 96 s sul thread principale | `map.rs:215, 401, 2010`; `terrain.rs:598`; `audio.rs:67, 407, 415-416` | Avvio bloccato e ~37 MB residenti per la musica; `STATUS.md` cita ~2,8 s storici per il terreno |

Tutte le issue sono state create con label `enhancement` + `codice` (#154 anche `ui`),
senza nuova label `performance` (non esiste nel repo). I corpi dichiarano che si tratta
di analisi statica e chiedono numeri prima/dopo nella PR.

### Note su #151

`separate_sites` (`world3d/infra.rs:140`) e `CountryLandIndex::sample_land_sites`
(`countries.rs:187`) hanno gia una cache: `STATUS.md` cita il fix FPS delle posizioni
siti (53 -> 75 FPS con la Russia). Restano pero ricalcolati a ogni frame resolve,
select, firma con `format!` e, nella UI, `flat_footprint_max_z_xy` e proiezione.
La issue chiede di completare la cache, non di rifarla.

### Note su #153

Il numero di particelle vive resta limitato dalla durata; il problema e il ricambio
(spawn/despawn) che passa dal command queue e cambia gli archetipi. Il conteggio
~400 scie/s viene dal codice (44 lane, 2-4 navi per lane, timer 0,28 s), non da misura.

## Candidati scartati o rimandati

- `mandate::evaluate` chiamato da `ui/shell.rs:260` quando `objectives.is_empty()`:
  `open_mandate` popola subito gli obiettivi, quindi non gira a ogni frame stabile.
- `player_nations` in `ui/tabs/politics.rs`: chiamato solo dentro azioni al click, non
  a ogni frame.
- `intelligence.rs:13` (`snapshot` di tutte le economie): solo se l'agenzia non esiste.
- Ricostruzione mesh occupazione a bucket 2% (`military.rs:642`): al cambio di bucket,
  non per frame; frequenza bassa, impatto da misurare se emerge nel profilo.
- `picking.rs update_hovered_province`: ha gia cache su mouse/camera fermi.
- `ui/labels.rs`: cache egui presenti; nessuna evidenza di spreco per frame.
- Ridisegno UI completo: costo non misurato; prima serve il banco #111.

## Approccio memoria e streaming

Decisione in `docs/adr/0003-performance-memoria.md`:

1. L'ECS resta lo stato autorevole e caldo; niente riscritture preventive SoA, arena,
   pool o double buffer senza misure.
2. Memory stream solo per I/O di persistenza (salvataggi, caricamento): prima si
   eliminano le copie (#105) e si rende asincrono l'elenco salvataggi (#104), poi si
   valuta eventualmente uno split hot/cold.
3. Ogni ottimizzazione performance-sensitive richiede misure prima/dopo nei casi
   previsti da `docs/rules/performance.md`.

## Misure mancanti (bloccate in questa sessione)

- Baseline release su GTX 1650 1600x900: FPS, p95/p99 frame, RAM, tempo di avvio.
- Build release `cargo build --release --locked` nel worktree avviata e interrotta dal
  restart del server; nessun dato raccolto.
- Prerequisito: #111 (banco di prova ripetibile + Tracy) per rendere confrontabili le
  PR di #151-#155.

## File modificati in questa sessione

- Nuovi: `docs/rules/performance.md`, `docs/adr/0003-performance-memoria.md`,
  `docs/track/performance-audit-2026-12-30.md`.
- Aggiornati: `AGENTS.md` (punto 12), `.github/pull_request_template.md`,
  `docs/CONTRIBUTING.md`, `docs/en/CONTRIBUTING.md`, `docs/README.md`,
  `docs/en/README.md`, `docs/AGENT-SETUP.md`, `docs/en/AGENT-SETUP.md`,
  `docs/ROADMAP.md`, `docs/en/ROADMAP.md`.
- Non toccati: file untracked preesistenti dell'utente (`docs/prompts/`,
  `native/assets/authoring/review/`, `native/assets/authoring/wind/`,
  `native/tools/polish_wind_glb.py`, `opencode.json`).

## Verifiche eseguite

- `python scripts/validate-agent-assets.py` -> `Agent assets OK: 7 skills, 8 rules,
  2 manifests, AGENTS.md` (rieseguito dopo le modifiche a AGENT-SETUP e ROADMAP).
- `git diff --check` pulito.
- Nessun gate Rust eseguito in questa sessione (nessuna modifica a `native/`).
