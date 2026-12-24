> **STATO: storico** — documento superato dallo stato attuale. Per la fotografia aggiornata vedi [STATUS.md](STATUS.md) o l'indice [README.md](README.md).

# Grafica native — stato 2026-12-24

## Base
- Locale riallineato a `upstream/main` `65e7561` (merge PR #40/#41); `origin/main` (fork) fermo a `fa1ef1a`, non usare come sorgente.
- WIP preservato sul branch `main`: 8 file `native/src` modificati + untracked (`map/planes/routes/ships/theme/view.rs`, spec UI in `docs/`).
- Graphify rilanciato: 2130 nodi, 5962 archi, 89 community (`graphify-out/graph.json`, `graph.html`, `GRAPH_REPORT.md`). Solo codice: per doc serve `/graphify --update` semantico.

## Build/test (questa sessione)
- `cargo build` ok, `cargo test` 78/78. Warning 57 → 23 (restano solo token `theme.rs` inutilizzati).
- CI `.github/workflows/native.yml` richiede anche `cargo fmt --check` e `cargo clippy -- -D warnings`: non verdi finché restano i 23 warning `theme.rs` (e fmt non eseguito sul WIP).

## Fatto oggi (non committato)
1. `native/src/main.rs`: cablati `PlanesPlugin` e `RoutesPlugin` (prima morti: le entità hanno `GlobeSurface`, `view.rs` le nasconde sulla mappa).
2. `native/src/planes.rs`: scala root 0.35; `native/src/ships.rs`: scala root 0.4. Prima, a zoom regionale, aereo/nave coprivano l'Europa (screenshot prima/dopo, dopo: `docs/grafica-2026-12-24.png`).
3. Verifica runtime: lancio debug, click Italia → Inizia, processo rispondente, rotte/archi/marker e navi visibili sul globo.

## Audit grafica (subagent, sola lettura) — cosa manca
- Bordi confine assenti in entrambe le viste: nazioni adiacenti si fondono. Fix suggerito: LineList mergiata dagli anelli esterni, `#13171d` alpha .78, mesh dedicata per player/selected.
- Mappa: framing di default troppo largo (`viewport_height=280`), pan senza clamp, zoom non ancorato al cursore, shift camera hardcoded 1600×900/pannello 390px (pannello reale 500px).
- Atmosfera: guscio piatto alpha .18, niente Fresnel; stelle monocrome; `DirectionalLight` inutile (tutto unlit); `ClearColor` diverso da oceano/void.
- Shell: `ui.rs` reimpone ogni frame uno Style inline che scavalca `theme.rs`; mancano rail 72px a tab, drawer flottante, inspector destro, ticker, tooltip cursore, transizione Globo↔Mappa (taglio secco).
- Spec in `docs/UI-NATIVE-*.md` 2026-12-24: Onda 1 consegnata, Onda 2 aperta (shell via `apply_theme`, label con collisioni, capitali/beacon, modi dati mappa).

## Prossimo passo consigliato
Bordi fusi (impatto leggibilità massimo, ~mezza giornata), poi framing mappa e rimozione Style inline duplicato in `ui.rs` (spegne anche i 23 warning).

## Confronto web (febbre/UI) vs Rust — 2026-12-24, screenshot in `docs/web-2026-12-24.png` e `docs/grafica-2026-12-24.png`
La web (`src/App.tsx` shell + 24 componenti in `src/components/`) ha: HUD con chip cliccabili colorati (PIL/Cassa/Debito/Energia/Consenso), flag+ruolo, data, pausa+1/2/4/8x, Salva e Menu; rail 72px con 9 tab e badge; drawer flottante con header/chiudi per sezione; inspector destro 356px per nazioni estere; ticker LIVE; toast; tooltip al cursore; label con nomi su mappa/globo; bordi paese; dock flottante con legenda e selettore Colori; modali (crisi, esito, elezioni, pausa, impostazioni, salva/carica multi-slot); slider economia/energia; ritratti, sparkline, emiciclo.
La Rust (`native/src/ui.rs`, monolite) ha: HUD sole label, pannello sinistro unico 500px sempre aperto con tutto impilato, dock edge-to-edge Mappa/Globo, avanza-giorno manuale in fondo al pannello, salvataggio singolo slot. Logica di governo/diplomazia/intel presente a bottoni, ma shell quasi assente.
Gap ordinati: (1) rail+tab+drawer gated, (2) tempo continuo 1/2/4/8x in HUD (manca il clock: `game.rs` ha solo `day`), (3) inspector destro estere, (4) ticker/notizie (manca anche lo stato), (5) modali, (6) chip HUD+legend/colori dock, (7) slider e card guerra, (8) tooltip cursore+toast.

## Fatto dopo il confronto (subagent A+C, verificato con lancio+screenshot `docs/rust-verify-2026-12-24.png`)
- Bordi fusi sul globo: LineList mergiata a `R+0.013`, `#13171d` alpha .78, dedup segmenti condivisi (`countries.rs:15,287,575`), solo anelli esterni, `GlobeSurface` (nascosti sulla mappa piatta).
- Chip HUD: DATA/NAZIONE/PIL/CASSA/ENERGIA/SPREAD come riquadri etichetta+valore (`hud_chip` in `ui.rs`), colori di stato solo da soglie gia' nel codice (cassa<0 crimson, energia<1.0 amber/<0.97 crimson, spread>140 amber/>=165 crimson). Non interattivi.
- Verifica mia: `cargo build` ok (22 warning, solo `theme.rs`), `cargo test` 79/79, lancio exe con click Italia→Inizia: chip e bordi visibili, processo rispondente. Aereo ancora chunky a zoom regionale (icona ~80px sull'Europa orientale nello screenshot).
- In corso: subagent D — rail 72px 9 tab + drawer gated per sezione in `ui.rs` (contenuto Notizie placeholder onesto). Poi resta il clock continuo 1/2/4/8x.

## Rail a tab (subagent D, verificata con lancio+screenshot)
- `UiTab` 9 varianti in `ui.rs`, rail 72px con bottoni 58×36 (Stato/Gov./Econ./Energia/Politica/Mondo/Guerra/Intel./Notizie), attivo evidenziato; drawer 500px mostra solo la sezione del tab (header con titolo, footer fisso Avanza/Salva). Notizie = placeholder onesto. `picking.rs`: rect rail in `ShellPointerBlock`.
- Verifica mia: `cargo build` ok (21 warning, solo `theme.rs`), `cargo test` 79/79, screenshot `docs/rust-rail-2026-12-24.png` (tab Stato) e `docs/rust-rail-econ-2026-12-24.png` (click Econ. → statistiche + IRPEF/Sanità). Limiti: click sullo stesso tab non chiude il drawer; ingombro sinistro 72+500px.
- In corso: subagent E — clock continuo pausa/1x/2x/4x/8x in HUD (`game.rs`/`ui.rs`), riusando le stesse funzioni/gate dell'avanzamento manuale.

## Clock continuo (subagent E, verificato a runtime)
- `ClockSpeed { speed, carry_secs }` risorsa separata in `game.rs` (non campi di `GameClock`: `economy.rs` costruisce letterali `GameClock { day }`); intervalli come la web (`SPEED_INTERVALS` in `src/App.tsx`): 1x 0,85s, 2x 0,42s, 4x 0,185s, 8x 0,075s/giorno; system `advance_continuous_time` in `ui.rs` con gate identici ai bottoni manuali (`time_blocked()`).
- Verifica mia: build ok (21 warning), test 83/83, lancio exe: bottoni 8x/4x/2x/1x/Pausa in HUD a destra (ordine inverso alla web), click 4x → data 2026-01-01→2026-01-17 in ~3s, chip ENERGIA ambra a 98% (`docs/rust-speed-2026-12-24.png`). Velocita' non salvata: riparte in Pausa.
- In corso: subagent F — modali egui per evento pending ed esito mandato in `ui.rs` (spostamento dei blocchi inline, stesse handler).

## Modali crisi/esito (subagent F, verificate a runtime)
- `draw_crisis_modal` (Window centrata 460px, titolo evento, scelte con preview) e `draw_outcome_modal` (360px) in `ui.rs`, chiamate da `draw_nation_panel` in ogni tab; blocchi inline rimossi, handler estratte (`run_pending_choice`, `acknowledge_player`). egui 0.36: niente `.open()` = niente X; i click dietro restano possibili, il blocco resta il gate `time_blocked`.
- Verifica mia: build ok (21 warning), test 83/83, lancio a 8x: evento "Sovraccarico nei Pronto Soccorso e Fuga dei Medici" comparso centrato con 3 scelte ed effetti, data ferma a 2026-03-02 (`docs/rust-modal-2026-12-24.png`).
- In corso: subagent G — inspector destro 356px per nazioni estere (Overview/Diplomacy/Intel, spostamento contenuti da Stato/Mondo/Intelligence).

## Inspector destro (subagent G, verificato a runtime)
- `Panel::right("inspector")` 356px in `ui.rs` solo con selezione estera, header `nome (iso)`, sotto-tab Overview/Diplomacy/Intel (`InspectorTab`); contenuti spostati dai tab Stato/Mondo/Intelligence senza duplicati; rect in `ShellPointerBlock.inspector` (`picking.rs`).
- Verifica mia: build ok (21 warning), test 83/83, click su Russia → inspector "Russia (643)" con sotto-tab, drawer Stato con rimando, camera centrata sulla selezione (`docs/rust-inspector-2026-12-24.png`). Limiti visti: Overview estera magra (solo Ricerca) vs web ricca di KPI; testo del sotto-tab attivo poco contrastato.
- In corso: subagent H — tooltip al cursore per la nazione hoverata (solo `ui.rs`, dati gia' letti oggi per l'hover).

## Modi colore mappa (subagent J, verificati a runtime)
- `MapMode { Politica, PilProCapite, Energia, Debito }` in `game.rs`; funzioni pure di banda in `countries.rs`; system `recolor_nations_by_mode` solo su `is_changed()` (mutazione `base_color`+`NationPaint.base`, mappa iso→metriche dalle entita' globo); selettori+legenda nel dock, dock 72→96px.
- Verifica mia: build ok (21 warning), test 87/87, click "Debito" → Italia rossa (>100%), Germania gialla (60-100), Russia turchese (<60), legenda corretta (`docs/rust-modes-2026-12-24.png`). Limite by design: snapshot al cambio modo, i colori non seguono le metriche nel tempo.
- In corso: subagent K (sola lettura) — scope slider economia/energia e backend ticker notizie.

## Slider + ticker/notizie (subagent L+M, verificati a runtime)
- Slider: getter `income_tax`/`vat_tax`/`budget_healthcare` in `economy.rs:1314-1324`; slider IRPEF/IVA/Sanita' in `ui.rs` applicati solo a `drag_stopped()` via delta a `run_fiscal`. Track egui resta stretta (~100px, `width()`/`add_sized` ignorati in egui 0.36) ma manopola in posizione corretta e valore nel box — drag non provato a schermo.
- Ticker: `news.rs` `NewsLog` (cap 100, 1 test), hook in `run_pending_choice` (evento+scelta) e transizione esito in `advance_one_day`/`run_pending_choice` via `push_outcome_if_new`; Panel bottom 36px "LIVE" sopra il dock; tab Notizie con lista newest-first. Non persistito nel save; rect ticker non in `ShellPointerBlock` (fix subagent N in corso, insieme all'hook esito sulla `evaluate` extra in `draw_nation_panel`).
- Verifica mia: build ok (21 warning), test 88/88; lancio a 8x → crisi risolta con click → ticker "LIVE Giorno 60 — Sovraccarico… — scelta: Stanzia fondi…" e tab Notizie con la voce (`docs/rust-news-2026-12-24.png`, `docs/rust-sliders-2026-12-24.png`).
- Fix subagent N + mio: hook esito anche sulla `evaluate` extra in `draw_nation_panel` e dopo "Proponi legge" in `draw_tab_politics` (plumbing `news` aggiunto); rect ticker in `ShellPointerBlock` (`picking.rs`). Build/test finali verdi (88/88). Resta: tooltip non esclude il rect ticker (irrilevante in pratica), persistenza notizie nel save.

## Polish mappa mondo — primo slice (2026-12-24, dopo push c09160d)
- Dati 50m: `scripts/export-world-countries.mjs` ora converte `world-atlas/countries-50m.json` (fallback NO_ID come la web) filtrando ai 173 ISO sovrani gia' modellati (178 feature mergiate, ~99k punti vs 9,9k). Test loader verde senza cambi al conteggio atteso.
- Postfx: aggiunti `Tonemapping::TonyMcMapface` esplicito + `Fxaa` (feature `bevy_anti_alias`) e sfera oceano/atmosfera 128×64. Bloom provato e RIMOSSO: lava i colori piatti (verificato a schermo).
- Verifica mia: build ok (21 warning), test 88/88, screenshot `docs/rust-50m-2026-12-24.png` — coste nettamente piu' fini (Grecia/Italia/ME) a parita' di zoom.
- Asset esterni valutati (subagent B): nessun crate ecosistema compatibile oltre Bevy integrato (`bevy_atmosphere` fermo a 0.16); `bevy_water` 0.20 esiste ma costo L e da adattare a sfera; texture NASA Blue Marble/Solar System Scope (CC BY) come fase successiva per oceano/specular, non urgenti col tema HOI4 piatto.
- In corso: subagent P — bordi ribbon triangolati su globo (sostituiscono LineList 1px) + bordi nuovi sulla mappa piatta.

## Bordi ribbon + framing mappa piatta (subagent P + mio fix, verificati a runtime)
- `ribbon_mesh_from_segments` in `countries.rs` (quad per segmento, cap estesi, riproiettati a `BORDER_RADIUS`, half_width 0.0045) sostituisce la LineList; `map.rs`: `flat_border_segments` + `flat_borders_mesh` (half_width 0.22°, z 0.005, entita' `MapSurface`+`Pickable::IGNORE`). Materiali propri, esclusi dal recolor. Test: 90/90.
- Verifica mia: screenshot `docs/rust-ribbon-2026-12-24.png` (bordi scuri ~2-3px sul globo) e `docs/rust-ribbon-mappa-2026-12-24.png` (bordi anche sulla piatta).
- Framing flat: `MAP_HEIGHT` 280→240 in `camera.rs` (provato 210: taglia i bordi laterali; 240 mostra il mondo intero con bande ridotte) — screenshot `docs/rust-mappa-2026-12-24.png`.
- Prossimi slice consigliati: atmosfera Fresnel custom in `globe.rs` (nessun crate compatibile), label majors via proiezione egui (`Camera::world_to_viewport` + centroidi), graticule ribbon.

## Atmosfera Fresnel (subagent Q + fix embedded, verificata a runtime)
- Shader WGSL custom (`native/src/shaders/atmosphere.wgsl`, registrato con `embedded_asset!` cosi' l'exe non richiede cartella assets — il primo tentativo via AssetServer falliva con "Path not found" accanto all'exe), materiale `AtmosphereMaterial` con uniform colore, rim `pow(...,3)` picco alpha 0.65, guscio BackSide a `R×1.10`, depth_write off.
- Verifica mia: build/test verdi (90/90), log senza errori shader, screenshot `docs/rust-fresnel-2026-12-24.png` — alone morbido sul limbo, disco pulito.

## Label majors sul globo (subagent R, verificata a runtime)
- Centroide shoelace dell'anello esterno piu' grande al load (`NationCentroid` in `countries.rs`, lon unwrap antimeridiano); deviazione documentata: componente separata invece di campo su `CountryShape`/`Nation` (i costruttori in `map.rs` fuori scope).
- Disegno in `ui.rs`: painter egui Foreground, top-40 per PIL + giocatore/selezionata/hover, culling emisfero `dot>0.12`, scarto fuori viewport/shell, ombra testuale, font fisso 11. Solo vista Globo (piatta in seguito). Conversione coordinate verificata a schermo: asse Y corretto.
- Verifica mia: build ok (21 warning), test 91/91, screenshot `docs/rust-labels-2026-12-24.png` — Denmark/UK/Germany/France/Turkey/Egypt/China ecc. ai centroidi giusti, leggibili. Nomi in inglese da Natural Earth (gia' cosi' nell'inspector). Limiti: niente decluttering, centroide planare, Russia su anello piu' grande soltanto.

## Soak anno 2026 completo (verifica runtime)
- Lancio exe, Italia, 13× "Avanza mese" risolvendo le crisi con click sulla modale: data HUD arrivata a **2027-01-26** (390 giorni), processo rispondente per tutto il giro (`docs/rust-soak-2027.png`).
- Esito: modale "Esito mandato — Default sovrano", ticker "Giorno 390 — Default sovrano", cassa −128.1 e spread 258: l'Italia lasciata passiva per tutto l'anno va in default (bilanciamento idle, non crash). Prima iterazione di soak si era fermata a 2026-01-31 per click a vuoto che deselezionavano la nazione — comportamento gate reale, non baco del gioco.
- In corso: subagent S (label anche sulla mappa piatta) e T (Overview inspector con KPI estere complete), entrambi solo `ui.rs`.

## Tooltip cursore (subagent H, verificato a runtime)
- `draw_hover_tooltip` in `ui.rs`: Area 220px a pointer+14 (flip/clamp in viewport), non interattiva, solo fuori dai pannelli shell. Dati: nome(iso), PIL, Energia, Debito/PIL, Spread, Blocco, Relazioni (esteri) — tutti gia' letti nel file per altre tab.
- Verifica mia: build ok (21 warning), test 83/83, hover su Francia → box "France (250), PIL 3210, Energia 122%, Debito/PIL 113.5%, Spread 74, Blocco Occidentale, Relazioni 70" (`docs/rust-tooltip-2026-12-24.png`).

## Modi colore mappa (scope subagent I, implementazione subagent J in corso)
- Recolor a costo quasi zero: materiali per-nazione esistenti (globo `countries.rs:61-77`, mappa `map.rs:79-94`), si muta `base_color` come `picking.rs:190-213`; `NationEconomy` solo sulle entita' globo → mappa iso→metriche costruita dalla query. `MapMode` nuovo in `game.rs` (oggi solo `MapView` Globo/Map). Modi minimi: Politica, PIL pro capite, Energia, Debito/PIL, 3 fasce ciascuno, snapshot al cambio modo (mai per-frame).

## Sessione continua batch 1-3 (verificata e pushata)
- Batch 1 (`ffc4e8e`): declutter label greedy + font scalato allo zoom (globo `clamp(66/dist,8,15)`, piatta `clamp(2640/height,8,15)`), NewsLog persistito nel save (`#[serde(default)]`, retrocompatibile), graticule ribbon, gradiente oceano a vertici (ancore #1d2f3f/#182430/#121c26). Screenshot `docs/rust-batch1-*.png`.
- Batch 2 (`3a1e14b`): scala aerei/navi `clamp(dist*0.082,0.18,0.5)` (fix B0001 `Without<TradeShip/TradePlane>` sulle query camera nei move system), clamp pan mappa piatta, tooltip nascosto se il box copre shell rect, sotto-tab inspector allineati alla rail. Screenshot `docs/rust-batch2-*.png`.
- Batch 3 CI: `cargo fmt` su tutto il crate (12 file), clippy fix meccanici (~53 needless_borrow), 21 `#[allow(dead_code)]` motivati sui token theme, 3 allow `too_many_arguments` sui system Bevy. Gate verificati di persona: `fmt --check`, `clippy --all-targets -- -D warnings`, `cargo test` 98/98, `cargo build --release` — tutti exit 0, zero warning.
- Restano aperti solo ritocchi: decluttering label piatte a zoom ravvicinato (font fisso relativo), persistenza gia' fatta, tooltip-vs-inspector risolto; prossimo naturale: label anche in zoom-out globale con soglia di area paese, atmosfera/liquido con texture NASA se si cambia tema da HOI4 piatto.
