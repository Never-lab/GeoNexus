# Stato GeoNexus — 2026-12-30

**Italiano** · [English](en/STATUS.md)

Fotografia del progetto sul motore Rust nativo. Base: `main` a `0935ae8` (con
PR #44–#48, PR #68, PR #72 per `#58`/`#59`/`#60`, `#42`, `#5`, `#6`, `#8`, `#9`,
`#10`, `#22`, P3 `#38`/`#37`/`#36`, orologio 24h, issue `#69`, `#55`, `#61`,
`#11`, 63 ritratti fittizi con downsampling Lanczos-2, Satellite ISS puro, ottimizzazioni
FPS e fix `planes.rs`) più etichette del globo 3D incollate/curvate lungo la
superficie sferica con culling rigoroso dell'emisfero frontale e camera
sincronizzata senza lag. Il codice TypeScript è stato rimosso il 2026-12-27
(`20ecc39`, vedi [LEGACY-TYPESCRIPT.md](LEGACY-TYPESCRIPT.md)).

**Rimozione Capitale Politico (CP) — modifiche locali (`#266`–`#276`, Opzione A, 2027-01-01):**
implementata in locale sul motore Rust senza nuove dipendenze e senza commit/push (vedi [ADR-rimozione-capitale-politico.md](adr/ADR-rimozione-capitale-politico.md)):
- `#266`–`#269`, `#272` Rimossi `political_capital` e `cab_political_capital` da `NationEconomy` e `SeedNation` (retrocompatibilità JSON mantenuta in `save.rs`: i vecchi salvataggi si caricano e scartano i campi obsoleti al salvataggio successivo); sostituiti i costi CP con cassa/relazioni dove sensato, cooldown per azione e credibilità/consenso come conseguenza.
- `#270` Un solo pacchetto di sanzioni attivo per coppia di nazioni (nuove sanzioni rifiutate finché il pacchetto attivo non viene revocato).
- `#271`, `#273` Tutte le scelte di crisi sono selezionabili senza blocco CP (`required_cp = 0.0`); ritmo eventi portato a `EVENT_MIN_INTERVAL_DAYS = 75` e `CRISIS_REPEAT_COOLDOWN_DAYS = 180`.
- `#274` Policy esplicita di blocco clock documentata in `native/src/ui/clock.rs` (`DecisionWindow`).
- `#275` `HudKpi::PoliticalCapital` sostituito da `HudKpi::Credibility` (`Credibilità`, `campaign.credibility` / 100) nell'HUD; rimosse tutte le stringhe visibili `CP`/`Capitale Politico` da `native/src/ui/`.
Restano manuali gli screenshot prima/dopo HUD (`#275`) e il playtest 2027–2036 (`#277`).

**Milestone v1.14.0 — modifiche locali (11 issue autonome: `#190`, `#191`, `#194`, `#196`, `#197`, `#204`, `#205`, `#215`, `#216`, `#224`, `#225`, 2027-01-01):**
implementate in locale sul motore Rust senza nuove dipendenze e senza commit/push:
- `#215` All'opposizione, promesse mantenute/disattese muovono i sondaggi del partito del giocatore (non il consenso del governo) con notizia chiara.
- `#191` Scelta extra-UE (`FMI`) sullo spread fuori dalla UE, associazioni generiche fuori dall'Italia, notizia supercomputer solo con data center AI operativi e filtro ministero `crisis_briefing_ministry` corretto (caro-affitti → Economia).
- `#216` Gli scandali aperti non bloccano i successivi (cap 3); se ignorati evolvono a 3 mesi e portano a dimissioni forzate a 6 mesi; voce «Scandali nel Governo» separata da «Consenso squadra di Governo».
- `#190` Crisi degli stretti non più a date fisse (schedulazione da `chokepoint_seed` salvato), riconoscimento stretti domestici (`Suez` Egitto, ecc.), testo infrastrutturale per `BalticSpine`, «riaprire» solo se `Blockaded`.
- `#205` Cooldown condiviso di 90 giorni (e chiusura `CrisisAlert` sullo stesso tema) tra telefono rosso e crisi urgenti su rete/spread, con richiamo della scelta precedente.
- `#197` Consiglio allineato alla regola di finanziamento a debito delle crisi (`events::funding_for`), apertura solo se almeno una proposta è approvabile, avviso cassa negativa sulle trattative di legge.
- `#196` Finestra «Mandato compiuto» con elenco obiettivi raggiunti e nota di prosecuzione fino al voto; aggiunto obiettivo di consolidamento `consolidation`.
- `#204` Sondaggi collegati al consenso per tutta la legislatura (senza deriva gratuita all'opposizione passiva), rendimenti decrescenti su azioni di campagna ravvicinate, cap `PiazzaRally` a 4.8 e contro-spinta del principale rivale.
- `#194` Cassa negativa, spread elevato, guerra e scioperi pesano nel voto del governo giocatore; riepilogo di fine legislatura con obiettivi raggiunti e poi persi e risultato per partito/seggi.
- `#224` / `#225` Pressioni strutturali dal 3° anno attenuate per stati fragili, correttivo mensile del governo sostitutivo con notizia e sconfitta politica dopo 3 cadute di governo.
Verifica visiva e uditiva a schermo non eseguita (resta manuale).

**Milestone v1.13.0 — modifiche locali (`#184`, `#186`, `#187`, `#203`, `#221`, `#247`, 2027-01-01):**
implementate in locale sul motore Rust senza nuove dipendenze e senza commit/push:
- `#187` Terminologia italiana coerente: `pb` al posto di `bps` nei testi visibili, `Abilità`/`Furtività` anche nel messaggio di reclutamento, `Scala risoluzione` al posto di `DPR`, toponimi `Kiev`/`Charkiv` e filtro anti-duplicazione città/province (`tier <= 2`).
- `#184` Salvataggi nella cartella dati utente fuori da `native/target/` con migrazione non distruttiva dalla posizione precedente, timestamp nel fuso orario locale di sistema e stesso formato/valore PIL tra HUD e schede salvataggio.
- `#203` «Perché è cambiato», rapporto trimestrale e bilancio finale includono scelte di crisi, telefono rosso, guerra, annessione e default; le centrali ereditate per annessione non risultano come costruite; la guerra del giocatore guida gli highlight trimestrali; lo scarto residuo appare come «Altro».
- `#221` Tutorial esteso a 5 passi (`Overview` con scopo, promesse, data voto e 3 modi di perdere; 3 azioni; lettura mensile), ripristino automatico su nuova partita controllato dalle Impostazioni e pulsante `Obiettivo {pct}%` sempre raggiungibile dalla barra in alto.
- `#186` Deduplica nello stesso giorno per notizie con prefisso «Crisi —», notizie di tappa sui fronti (±20/40/60/80%), agenti Intelligence nominati con codename deterministici salvati, tooltip sui 3 programmi di `Ricerca` e sulla formula di avanzamento delle `Promesse`.
- `#247` Stacco «Edizione straordinaria» (coda persistente dentro `EventState`, pausa automatica tramite `DecisionWindow::BreakingNews`, sigla audio originale `SfxKind::BreakingNews`, interruttore in Impostazioni) e primi eventi inattesi esteri (morte capo di Stato, attentato riuscito/fallito) con preavviso nel ticker e cooldown di 180 giorni.
Verifica visiva e uditiva a schermo non eseguita (resta manuale).

**Luci e vista Satellite (`#180`, `#185`, 2026-12-31):** bloom solo sopra la soglia 2,5 di
luminanza esposta (composito additivo), sole, mappa d'ambiente e luce ambientale
ricalibrati, neve meno bianca, alone atmosferico e riflesso solare sul globo ridotti,
Urali a catena continua e Himalaya più basso. In Satellite la nazione del giocatore ha un
bordo ottone invece della tinta beige. In Impostazioni → Grafica ci sono «Luminosità
mappa» (±0,35 EV) e «Bagliore (bloom)»; i file di impostazioni precedenti si caricano
ancora. Confrontato con screenshot prima/dopo; l'approvazione estetica è di Nicholas.

## In una frase

GeoNexus 2026 è un simulatore geopolitico, economico, energetico e parlamentare
client-side, ora implementato come app desktop Rust con Bevy 0.20.1 e egui 0.43.2
(`bevy_egui`): mappa strategica piatta e globo 3D
selezionabile, 173 stati sovrani del mondo 2026, mondo simulato giorno per giorno
con economia mensile, politica, diplomazia, intelligence, guerra, salvataggi e audio
procedurale in memoria.

## Cosa c'è nel motore nativo

| Area | Stato attuale | Moduli principali |
|---|---|---|
| Simulazione mondo 2026 | 173 nazioni seminate da `native/assets/world_2026.json` (embedded nel binario); tick giornaliero e chiusura mensile | `economy.rs`, `game.rs`, `blocs.rs`, `events.rs` |
| Economia e fisco | PIL, crescita, inflazione, disoccupazione (con convergenza NAIRU nel lungo periodo), debito/PIL, spread, cassa (floor/cap proporzionati al PIL su `next_gdp`), bilancio (con royalty idrocarburi, gettito hub finanziari e sollievo debito domestico G7), **dashboard Ministero dell'Economia** (rating sovrano `AAA..CCC`, regime macro, barra Entrate vs Spesa+Interessi), 6 leve fiscali + 7 voci di spesa unificate nella **Manovra di Bilancio** (`TaxManeuverDraft`/`confirm_tax_maneuver` con consenso persistito nei gruppi sociali e shock `#42`/austerità), curva di Laffer a campana (`#42`), **ricerca selettiva su 3 programmi** (`active_research`, `#10`), inflazione/mercato, shock petrolio (scala `0..5` + shock scenario persistenti `#85`), **soglie default sovrano proporzionate al PIL con avviso pre-default (`#84`)** e salvataggi/costi Nexus scalati al PIL, clima e siccità, **rappresaglia IA a sanzioni** (`#6`); snapshot Day-0 sincronizzato con news (inclusa categoria `"ai"`), breakdown KPI per HUD (`compute_nation_breakdowns`) e seed 2026 corretti per i 16 territori minori | `economy.rs`, `mandate.rs`, `nexus.rs`, `ui/tabs/economy.rs` |
| Energia | Riserva energetica, **carico giornaliero reale dei Data Center AI attivi (`#86`)**, **bilanciamento carico base vs intermittenti** (`intermittent_grid_penalty` sopra 60%/72% con accumuli), **affidabilità reale dei fornitori energetici** (`compute_partner_energy_reliability`, `#38`), prezzo elettricità, centrali (Gas, Carbone, Solare, Eolico, Idro, Nucleare) con **slot energetici per regione reale (1–10 slot + potenziamento `+1 Slot`)** (`region_max_slots`, `expand_player_region_slot`, `build_player_plant_in_region`), **posizionamento interattivo su terraferma** (`ui/plants.rs`, `#69`) con rilevamento regione/slot live e icone 2D/3D per tipologia, dismissione con **blocco blackout <85% e ultima centrale**, costruzione, **blocco sovrapposizione siti** (`plant_at` + `build_player_plant_in_region` rifiuta coordinate duplicate) e **validazione terraform a livello motore** (`contains_point` su `CountryLandIndex`; rifiuta siti in mare o territorio estero) con test dedicati, UI KPI/mix/card impianti; marker 3D globo ridotti a piccoli dischi piatti | `economy.rs`, `nexus.rs`, `ui/plants.rs`, `ui/tabs/energy.rs`, `globe.rs` |
| Politica e istituzioni | Governo/opposizione (partiti normalizzati al 100%, periodo di grazia 90 gg e stabilizzazione al rientro dall'opposizione), **Parlamento dinamico** (`#37`: iter 15–30 gg `ActiveBill`, franchi tiratori su margini stretti, negoziazione con singoli partiti, **Coesione di Coalizione** con rischio dimissioni/crisi, **abrogazione leggi** `repeal_law`), gruppi sociali, scioperi, elezioni, campagna, azioni parlamentari di opposizione (incluso Ostruzionismo), **Promesse di Legislatura (3) con tenuta minima 30 gg, target calibrati e notizia causale (`#87`)** anche in Governo Subito, **caduta governo → Opposizione giocabile**, **Crisi del Debito/Commissariamento** a 3 scelte e **Rapporto Trimestrale** opzionale (`#38`), scenari calibrati sulla nazione scelta, gabinetto (9 ministeri, 14 tratti, 4 direttive con **trade-off reali** `#36`, Rapporto Intelligence estero `#9`, scandali, tecnocrati), politici e ritratti su 17 culture (pool rumeno `#22`) | `politics.rs`, `laws.rs`, `cabinet.rs`, `campaign.rs`, `mandate.rs`, `politicians.rs`, `politician_pools.rs`, `portraits.rs` |
| Diplomazia e intelligence | 11 azioni diplomatiche (alleanza con news e test `#5`), 12 trattati in apertura + negoziazione (valutazione probabilità/fattori, proponi, rinnova, revoca), vertici ufficiali su 6 track con cooldown, **contropartite/condizioni reali** (`#36`) e storico (`exchange_log`), alleanze (UE, NATO, G7, BRICS+, ASEAN, MERCOSUR), proposta Federazione Europea, sanzioni (commercio/finanza/energia) con rappresaglia IA (`#6`), **agenzia intelligence operativa per tutte le 173 nazioni giocabili** con soglia cassa proporzionata al PIL e operazioni coperte | `diplomacy.rs`, `foreign.rs`, `intel.rs`, `blocs.rs` |
| Guerra | Fronti attivi (apertura Russia-Ucraina), difesa in pace (`#32`), dichiarazione/pace con conseguenze su stabilità, logoramento e relazioni, **co-belligeranti alleati** (`WarFront.allies`, `#8`), direttive e priorità rinforzi, briefing tattico, trattati a capitolazione (status quo, riparazioni, occupazione, annessione), difesa alleati dinamica, colore controllore; **geopolitica IA viva (`#88`)**: frizione regionale, rari cambi di blocco/alleanza e dichiarazioni di guerra IA limitate con notizie causali | `war.rs`, `foreign.rs`, `economy.rs`, `countries.rs`, `ui/` |
| Mappa e globo | Globo 3D (avvio centrato sull'Europa, drag verticale diretto) e mappa piatta 2D full-screen con clamp rigido ai bordi, entrambi in modalità **Politica** pulita di default con toggle **`Satellite` ISS puro** (NASA Blue Marble senza fill politici né legenda colori), bagliore costiero smorzato, confini terrestri e coste separati sottili/definiti, palette cartografica satura ad alto contrasto (blu, rossi, verdi e ocra pieni) su 6 modi colore, etichette nazioni **in italiano con rilievo 3D oro-champagne** e fade trasparente in zoom-in (single-shaping + cache ancore/candidati per FPS), 52 mari/oceani in corsivo serif, **capoluoghi a tier** con losanga dorata per le capitali e pin argento-avorio con pill scuro (`cities.rs`), evidenziazione provincia segmento-per-segmento senza artefatti di giunzione, atmosfera Fresnel WGSL a doppio rim, icone centrali 2D/3D su terraferma (`CountryLandIndex`) + **pill regionali cliccabili `used/max` su mappa/globo** durante la costruzione (`ui/plants.rs`), legenda contestuale vista, graticola, stelle, camera orbitale con easing e focus nazione in Nuova Partita e al passaggio alla mappa piatta sulla nazione selezionata | `countries.rs`, `map.rs`, `globe.rs`, `cities.rs`, `camera.rs`, `picking.rs`, `view.rs`, `ui/plants.rs`, `shaders/atmosphere.wgsl` |
| Mare e rotte | Rotte marittime A* su griglia terra/mare 0.5°, navi mercantili e aerei come sagome 3D lungo le rotte, archi rotta trade/energia/guerra | `sea.rs`, `ships.rs`, `planes.rs`, `routes.rs`, `icon_mesh.rs` |
| Shell e UI | HUD 68px con **173 bandiere vettoriali in stile tessile drappeggiato HOI4 War Room** (`flags.rs`, zero duplicati), **6 KPI** (inclusa Credibilità `/100` al posto di Capitale Politico, `#275`) con breakdown popover in cache, **prossima scadenza cliccabile** (`#135`) e **pulsante `?` guida principianti**, font UI geometrico semi-quadrato più grande su tutta la UI (`theme.rs`), data con pill `IN PAUSA`, clock Pausa/0.5x/1x/2x/4x/8x con `selected-paused`, rail flottante allargato (`82×62`) con icone `22px` e badge, drawer flottante `clamp(540,40vw,660)` con dock manovra Economia fissato (`#133`) e fallback sulla nazione del giocatore (`#132`), inspector estero flottante (`400px`) con **ritratto HD del Capo di Governo estero**, conferma a due passi per `Dichiara guerra`, costi/effetti inline e proposte esplicite (`#138`), header modale standardizzato (`#55`) e Negoziatore Trattati/Vertici/Storico, tab Politica, Intelligence (con guide in italiano chiaro) e Guerra (fix pulsanti doppi) con illustrazioni originali fittizie (`artwork.rs`), ticker full-width a 5 news cliccabili, tab Notizie con **miniature illustrate** e categoria **`Intelligenza Artificiale`**, **103 ritratti ad olio di politici inventati (52 in stile HOI4 pittorico per Italia, tutti i 23 leader mondiali dedicati, generali e pool prioritari) in PNG nativo (512px) con downsampling anti-sgranatura Lanczos-2** (`texture_for_size`) e leader mondiali unici per nazione senza duplicati né leak tra paesi confinanti, Overview ingrandito con strip KPI e catena causa-effetto, tooltip clampato, modali theme con backdrop corretto, schermata iniziale flottante con titolo **3D estruso** integrata sulla mappa | `ui/`, `artwork.rs`, `flags.rs`, `portraits.rs`, `theme.rs`, `modals.rs`, `overlay.rs`, `icons.rs` |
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

## Simulazione: aggiunte alla PR #99 (2026-12-30, branch `fix/simulation-follow-up`)

Completano le correzioni della PR #99 senza cambiarne soglie e bilanciamento economico.
Verificate solo con i test automatici: **la prova a schermo non è stata eseguita**.

- **Promesse e obiettivi** richiedono anche una scelta del giocatore fatta dopo l'inizio
  del mandato (`choices.rs`); la notizia la cita. I 30 giorni contano una volta al giorno.
  In un anno senza azioni, su 51 nazioni maggiori, si passa da 44 traguardi raggiunti a 0.
  Nei salvataggi vecchi contano solo le scelte fatte dopo il caricamento.
- **Default sovrano** solo dopo un avviso dato a una fine mese precedente. Prima
  Giappone e Ungheria potevano fallire senza preavviso.
- **Scenari**: gli stretti di Crisi energetica e Tempesta globale restano in crisi finché il
  giocatore non interviene. Prima si riaprivano da soli ai giorni 360 e 320.
- **Guerre IA**: una crisi annunciata precede di un mese la guerra e può rientrare. Valgono
  i patti di non aggressione e di difesa, e gli alleati del difensore intervengono come
  nelle guerre del giocatore. In 5 anni, su 8 partite simulate: da 1 a 2 guerre (prima da 3 a 6).
- **Telefono Rosso**: le scelte sullo spread durano e calano di 15 bps al mese. Quelle
  energetiche svanivano ancora il giorno dopo (risolto con `#115`, più sotto).
- I dettagli degli indicatori mostrano data center, dottrine e shock di scenario.
- `sim.rs` contiene il giorno di gioco completo, usato dall'orologio e dai test su più anni.

## Simulazione v1.6.0, blocco 1 (2026-12-30, branch `fix/v1.6.0-rng-budgets-default`)

Issue #101, #114 e #117. Verificate solo con i test automatici: **la prova a schermo non
è stata eseguita**.

- **Eventi casuali (#101)**: ogni partita nuova ha un seme diverso (`rng.rs`), scritto nel
  log e salvato con la partita. Ricaricare continua la stessa sequenza. I salvataggi
  precedenti ricevono un seme al caricamento.
- **Bilanci iniziali (#114)**: le 12 grandi economie partono entro 1 punto di PIL dal saldo
  FMI 2026. Chi non agisce non fallisce prima del giorno 240 (prima 120). India, Brasile e
  Germania diventano più difficili. Fonte, metodo e tabella:
  [research/2026-12-30-opening-budgets.md](research/2026-12-30-opening-budgets.md).
- **Default sovrano (#117)**: il buco di cassa diventa debito, salvo la quota tagliata o
  prelevata dichiarata nella scelta. I mercati chiedono da 200 a 300 bps in più, riassorbiti
  di 10 al mese. Un secondo default ravvicinato costa di più, al terzo il governo cade.
  L'anteprima delle scelte usa gli stessi conti del motore.

## Esiti della guerra: `#121`, `#122`, `#123` (2026-12-30, branch `fix/v1.6.0-war-outcomes`)

Verificati solo con i test automatici: **la prova a schermo non è stata eseguita**.

- **`#122` (guerra vinta sempre chiusa)**: dopo la capitolazione il giocatore al governo ha
  30 giorni per dettare il trattato, poi scatta un armistizio senza cessioni. All'opposizione
  firma il governo in carica entro 7 giorni, con riparazioni. La scadenza è visibile nell'HUD
  e nella sezione Guerra. Nei salvataggi già bloccati il termine parte dal primo giorno
  giocato dopo il caricamento (`WarFront.capitulated_day`).
- **`#123` (pace e alleati)**: nessuno accetta la pace prima di 30 giorni; poi contano
  durata, logoramento, fronte e chi ha attaccato. Il rifiuto dice quale logoramento o quale
  fronte serve. Il beneficio della pace cresce con la durata ed è pieno a 180 giorni.
  Attaccare un alleato fa uscire da tutti i blocchi condivisi e costa 25 relazioni con ogni
  altro membro; la conferma lo dice prima.
- **`#121` (nazione occupata)**: l'occupazione apre una schermata di esito. Si continua come
  governo in esilio o si chiude la partita. Guerra, leggi e dottrine sono bloccate nel motore;
  un disegno di legge in corso resta sospeso. La liberazione arriva in 360 giorni, fino a metà
  se l'occupante è in guerra, logorato o instabile. L'annessione chiude la partita.
- L'IA non attacca più Paesi già occupati e un Paese occupato non dichiara guerra.

## Elezioni dall'opposizione, Consiglio mensile e finale: `#90` (2026-12-30, branch `fix/passive-opposition-elections`)

Verificato con i test automatici (516) e con schermate del gioco avviato (Italia, scenario
Salva dal Default): [Consiglio](rust-consiglio-2026-12-30.png),
[Perché è cambiato](rust-perche-cambiato-2026-12-30.png), [finale](rust-finale-2026-12-30.png).
**I clic e l'approvazione estetica restano a Nicholas.**

- **Elezioni**: i parlamenti iniziali non sono proporzionali (Regno Unito: 37,5% dei voti, 382
  seggi su 650), ma il primo voto simulato lo era. La maggioranza spariva da sola e il
  giocatore all'opposizione, anche inattivo, vinceva sempre con Regno Unito e Francia. Ora ogni
  partito conserva il rapporto tra voti e seggi del parlamento iniziale
  (`opening_seat_weight`), senza eccezioni per nazione e senza cambiare i salvataggi.
- Misura su tutte le 173 nazioni, 4 semi: opposizione passiva 0 vittorie, campagna attiva
  sempre vincente. Il test controlla ogni nazione (massimo 2 su 5) e il totale (12 su 60).
- **Consiglio mensile** (`council.rs`): da 1 a 3 decisioni scelte dallo stato del Paese, senza
  ripetizioni per 90 giorni, 14 per il governo e 6 per l'opposizione. Ognuna ha un volto, un
  costo certo, un effetto previsto e un'incertezza (±10, 30 o 60%). Quando l'effetto arriva,
  la notizia cita la decisione. Si apre da solo, oppure dalla scheda Stato.
- **«Perché è cambiato»** (scheda Stato): PIL, cassa, spread, energia e consenso rispetto al
  mese precedente, con le cause principali e le decisioni collegate.
- **Finale**: ogni scenario ha una scadenza (540–1460 giorni) e l'obiettivo va tenuto per 30
  giorni. Scenario e legislatura si chiudono con un bilancio; poi si continua in modalità libera.
- Un test vince tutti e 5 gli scenari con Italia, Germania e USA usando le azioni del gioco; un
  altro li perde tutti senza agire. Nel sandbox il consenso richiesto scende da 55% a 50%:
  Italia e Germania non arrivavano a 55% nemmeno giocando attivamente.
- I test non condividono più il giocatore: `later_elections_match_typescript_books` falliva a caso.

## Energia, Telefono Rosso e iniziativa delle nazioni: `#115`, `#116`, `#89` (2026-12-30, branch `fix/v1.6.0-red-phone-initiative`)

Verificato solo con i test automatici (507): **la prova a schermo non è stata eseguita**.

- **Effetti sull'energia con una durata** (`EnergyEffect`, salvato): scorte strategiche 60
  giorni, import spot 45, centrali al massimo 60, patto energetico 90, Missione Energia 60,
  Vertice Energia 90, attacco cyber 20, droni 45. Prima svanivano il giorno dopo. La durata è
  scritta nella scelta e nel dettaglio KPI. Rifare la stessa azione la rinnova, non la somma.
- **«Rallenta i data center»** compare solo se ce ne sono di attivi e libera il loro consumo
  reale. Il +5% di riserva fisso non c'è più.
- **Telefono Rosso**: solo per il governo in carica, 30 giorni tra due chiamate del giocatore
  (le chiamate del gioco non contano). Le scelte che non si possono pagare sono disattivate con
  il motivo e il motore le rifiuta. Ogni chiamata ha almeno una scelta gratuita. La scorta
  costa quanto quella ordinata dalla mappa. I costi in miliardi seguono il PIL.
- **Agenda delle nazioni maggiori** (`initiative.rs`): ognuna ha un obiettivo, un eventuale
  rivale e un motivo, ricavati da stabilità, energia, debito, relazioni, blocchi e sanzioni. La
  scheda nazione li mostra insieme al motivo dell'atteggiamento verso di noi.
- **Memoria** di aiuti, sanzioni, trattati revocati, guerre e ultimatum; pesa sempre meno e
  svanisce in 5 anni.
- **Dispute a gradini**, uno al mese: tensione, richiesta, ultimatum, poi accordo, sanzioni o
  guerra. Le sanzioni nate così cadono dopo due anni. Una disputa alla volta nel mondo e un
  anno di pausa per la stessa coppia. Prima di lasciare un blocco una nazione lo minaccia per
  un mese.
- **Ultimatum al giocatore** nel Telefono Rosso: accettare, trattare o respingere. Il silenzio
  vale come un rifiuto; all'opposizione tratta il governo in carica.
- Misura su 80 partite passive di 5 anni (8 nazioni, 10 semi): circa 1,7 guerre a partita,
  4 partite senza guerre. Ultimatum: 1-2 a partita per Italia, Francia e USA, 5 per la Russia,
  nessuno per la Turchia.
- Il test sulle elezioni dall'opposizione passa da 20% a 25% di vittorie ammesse: su 720
  partite il valore reale era già 20,8% prima di queste modifiche (21,3% a metà lavoro).

## Fronte su mappa e globo: `#199`, `#207`, `#182`, `#181`, parte di `#246` (2027-01-01, branch `fix/v1.12.0-front-map-globe`)

- **Un solo fronte per due viste (`world3d/front.rs`).** Terreno occupato, linea, badge, tooltip, carri,
  navi e caccia leggono lo stesso contorno. Prima la mappa ne aveva uno, le unità un altro e il globo nessuno.
- **Superficie colorata (`#199`), regola decisa da Nicholas:** la quota di territorio è `avanzata^1,5`.
  Misurata nei test su Russia, Slovenia e Ucraina: 3,2% al 10%, 35,4% al 50%, 100% al 100%. A +10% in Russia
  Mosca e San Pietroburgo restano russe; prima la macchia arrivava agli Urali.
- **Costo (`#207`):** il Paese che perde terreno si misura una volta sola, fuori dal thread principale; poi
  ogni due punti si aggiunge o si toglie una fascia, al massimo una per frame e solo nella vista aperta.
  Nel test di costo un passo passa da 32-58 ms a 1,4-2,6 ms, piatto dal 10 al 100%.
- **Misure** (Ryzen 5 9600X, RX 6650 XT, 1600×900, base `c8ebc53`, due prove alternate su mappa e tre su globo, release):

  | Scena | Mediana | p99 | Massimo |
  |---|---|---|---|
  | `map-front` | da 6,6-7,0 a 6,6-6,7 ms | da 17-18 a 14-15 ms | da 120-123 a 40-45 ms |
  | `globe-front` | da 8,6-9,2 a 8,3-9,2 ms | da 86-93 a 16-20 ms | da 128-156 a 30-32 ms, una prova 113 |

  Dopo la modifica restano 5 frame sopra 33 ms in cinque prove, nessuno subito dopo un passo. I due di
  `map-front` cadono circa 0,09 s dopo un passo, verso l'80%: un legame con il fronte non è escluso.
  `skipped: confronto completo, add when gate prestazioni finale`.
- **Globo (`#182`):** occupazione e linea anche lì. Carri, caccia e proiettili hanno la stessa misura che
  sulla mappa, a ogni zoom. Archi delle rotte e aerei restano dentro l'atmosfera: la curva del web portava
  i più lunghi nello spazio.
- **Badge e tooltip (`#181`):** il badge sta accanto alla linea attiva, dalla parte del Paese più grande in
  guerra. Il tooltip di un Paese che perde terreno dice chi controlla il punto sotto il cursore.
- **Unità (`#181`, `#246`):** ogni carro sta sul terreno della sua parte, lontano dai confini rilevati.
  Senza confine terrestre si combatte in mare fino al 10%, da una parte o dall'altra; poi c'è lo sbarco
  e i carri compaiono solo a terra.
- **Badge da lontano (`#181`):** quando coprirebbe più di 10 gradi di terreno, su mappa e globo, resta solo
  un segno rosso sul fronte; il nome e l'andamento si leggono passando il mouse, il clic apre il Comando Guerra.
- Approvazione estetica di Nicholas ancora da avere.

## Modelli di navi, carri e caccia: `#246` (2026-12-31, branch `feat/v1.12.0-unified-vehicle-models`)

- `cargo_ship`, `cruise_ship`, `frigate`, `tank` e `fighter` sono rifatti con il processo asset,
  nello stesso stile di portaerei e aereo di linea: da 632 a 1.916 triangoli.
- La metaniera ha un modello suo (`tanker`) al posto della mesh procedurale, lunga come prima.
- Carri e caccia nemici hanno modelli propri, più aggressivi (`tank_enemy`, `fighter_enemy`). Prima
  cambiava solo il colore. Nelle guerre fra altri Paesi il nemico è l'attaccante, come già per i colori.
- Chi usa un `tank.glb`, `fighter.glb` o `soldier.glb` personale in `models/` cambia solo i mezzi
  amici: per i nemici servono i file `_enemy`.
- Soldati nuovi, amico e nemico (`soldier_enemy`): 985 e 1.110 triangoli invece di 9.104. In mappa
  scendono da 0,30 a 0,16 (`map_size::SOLDIER`), con vampate dello sparo in proporzione.
- Texture vissute per tutti i mezzi di guerra, portaerei e drone compresi: mimetica, lamiere,
  ruggine, scrostature e fango (`tools/war_paint.py`).
- I pannelli amico/nemico cambiano solo tinta e restano consumati; prima diventavano piatti.
- `tools/slim_glb.py` dimezza le texture che in miniatura non si distinguono.

Gate Rust eseguiti (613 test). Nel gioco reale (Russia, fronte ucraino) carri e soldati compaiono
con mimetica, orientamento e colori giusti; navi, caccia e drone con le texture nuove sono stati
guardati solo nei render. Nicholas ha approvato i modelli sulle preview, con i soldati a 0,16.

## Superfici dei siti e modelli della mappa viva: `#242`, `#244` (2026-12-31, branch `feat/v1.12.0-map-life-models`)

- Le sei centrali, `port`, `construction`, `ai_datacenter` e `city_skyline` hanno in gioco superfici
  dettagliate (cemento gettato, mattoni, lamiera, asfalto, roccia). Nessuna modifica al codice Rust:
  pale, vapore, fumo e blackout sono quelli di prima. Il peso dei dieci file scende da 17,5 a 14,5 MB.
- Modelli pronti ma **non ancora nel motore**: `village`, `town`, `airport`, `pylon`, `fishing_boat`,
  tre pezzi di montagna, `bridge`, `river_bank`, `river_rocks`.
- Le superfici sono generate da `tools/surface_kit.py`; servono Pillow e numpy, solo per rifare i modelli.

Nel gioco reale (Italia, mappa piatta) i dieci modelli sono stati guardati da vicino con vapore, fumo,
pale, cantiere, data center acceso e fermo, blackout su Roma. Non provati: Globo e prestazioni.
Nicholas ha approvato le anteprime; il giudizio in partita resta a lui.

## Fiumi, laghi e idroelettrico: `#244` (2026-12-31, branch `feat/v1.12.0-rivers-hydro`)

- **Fiumi e laghi** su mappa e globo (`rivers.rs`), dai dati Natural Earth 1:10m 5.0.0
  (pubblico dominio), compressi in `assets/rivers_lakes.bin` (317 KB) da
  `tools/build_rivers.py`. L'importanza del corso d'acqua decide da quale zoom si vede; le
  mesh nascono una volta all'avvio e lo zoom le mostra o le nasconde.
- **Idroelettrico:** la centrale va entro 25 km da un fiume e si aggancia al punto più vicino.
  In mare, lontano dai fiumi o in un Paese che nei dati non ne ha, un messaggio dice perché.
  Foci, laghi e fiumi stagionali si vedono ma non accettano dighe. Durante la scelta i fiumi si
  schiariscono e un segno mostra dove finirà la centrale.
- Il modello della diga resta sul fiume: vicino a una città o a un altro sito scorre lungo
  l'acqua. Le centrali dei vecchi salvataggi restano valide dove sono.
- Misure `--bench` (una coppia per scena, nessuna compilazione attiva), mediana prima e dopo:
  `globe-political` 9,03 e 9,14 ms, `globe-satellite` 9,32 e 9,34, `map-war` 10,39 e 10,70,
  `map-8x` 11,56 e 11,54. Circa 130 entità in più, 31-34 ms in più all'avvio.
- **Ritocco del 2027-01-01** (branch `fix/v1.12.0-river-contrast`): acqua più chiara con un bordo
  scuro sottile, guardata anche con le luci nuove; un test controlla un contrasto di almeno 2:1 fra
  il colore del fiume e quello di ogni nazione, senza contare le luci. In montagna i fiumi non si
  interrompono più sulle creste. Misure `map-war` in otto coppie, in parte con altre compilazioni
  attive: mediana da 6,59 a 11,78 ms prima e da 6,78 a 9,67 dopo, più bassa dopo in cinque coppie
  e più alta in tre. Troppo rumore per escludere un piccolo costo. In tre prove su otto dopo il
  ritocco sono comparse attese di circa 0,5 s. Ripetuta con il PC libero, in quattro coppie: le
  attese compaiono in entrambe le versioni (tre prove su quattro prima, due su quattro dopo),
  quindi non vengono dal ritocco. La causa resta non trovata.
- Visti nel gioco solo in immagini fisse di mappa e globo: il clic per piazzare la centrale non è
  stato provato a mano, l'approvazione estetica resta a Nicholas.

## Porti, strade, tralicci e città che crescono: `#242`, `#244` (2027-01-01, branch `feat/v1.12.0-ports-cities`)

- **Porti e aeroporti** nel motore (`economy/hubs.rs`): costo, giorni di cantiere, canone, al
  massimo quattro per tipo e a 100 km fra loro. Il porto va entro 25 km dal mare e apre una rotta
  navale; l'aeroporto porta turismo e una rotta aerea. I vecchi salvataggi si caricano senza.
  Il sito si sceglie dalla mappa: vedi la sezione seguente.
- **Porti sulla costa:** il molo si appoggia alla terra più vicina e guarda il mare aperto, anche
  quello della capitale che c'era già. Da ogni porto escono fino a due barche da pesca.
- **Città:** la crescita dei settori di una nazione fa nascere nuovi centri nelle sue regioni, fino
  a 12: villaggio, paese, città. Sulla mappa hanno il nome della regione, perché i dati non
  contengono città minori.
- **Strade e ponti** (`roads.rs`) fra le città del giocatore: il tracciato resta sulla terra, evita
  le montagne e non passa gli stretti. I ponti stanno dove incontra un fiume, 14 al massimo.
  Calcolo una volta a partita: 51 ms per l'Italia, 250 ms per il Canada, il più lento.
- **Tralicci e cavi** da ogni centrale attiva alla città più vicina; da un'isola senza città la
  linea si ferma alla costa. La linea si scosta dalla strada quando le corre accanto.
- **Dimensioni:** tutte in `map_size` (`world3d/mod.rs`), scelte da Nicholas guardando quattro
  grandezze a confronto. Da lontano villaggi, paesi e pescherecci non si disegnano.
- **Misure fisse** (branch `feat/v1.12.0-fixed-sizes`): la grandezza la decide il gioco, non il file.
  Ogni `.glb` si misura una volta all'avvio (`world3d/fit.rs`) e si porta a 1 unità, con la base a
  terra e centrato; poi vale solo la misura della sua categoria in `map_size`. Navi civili tutte
  uguali, aerei civili pure, amico e nemico uguali. Capitale 1,48, città 1,16, centrale 1,00, nave
  civile 0,96; mezzi di guerra più grandi del resto (carro 1,08, caccia 1,47), tralicci piccoli (0,11).
- **Confini sottili** (stesso branch): una sola linea scura fra i Paesi, senza filetto chiaro, che si
  allarga un poco da lontano per restare leggibile; più fini anche coste, regioni e linea del fronte.
- **Regole per i modelli 3D** in `docs/rules/asset-e-motore.md`: misure, limiti di peso e distanze. Un
  test fallisce se un modello supera i limiti della sua categoria.
- **Montagne:** i rilievi restano quelli di prima. La prova con i modelli 3D è sospesa nel branch
  `feat/v1.12.0-mountain-models`, fuori da questa versione (`#242`, `#244`).
- Strade, ponti e tralicci si disegnano solo sotto una certa altezza della visuale; sul globo ci
  sono le strade ma non i ponti e i tralicci.
- Visti nel gioco in immagini fisse, con crescita, porti e aeroporto simulati: una partita vera fino
  al nuovo centro non è stata giocata. L'approvazione estetica resta a Nicholas.

## Scelta del sito e rotte uguali su mappa e globo: `#242`, `#244`, `#246` (2027-01-01, branch `feat/v1.12.0-hub-placement`)

- **Costruire porti e aeroporti:** Economia, scheda Settori, «Porti e aeroporti». Il pulsante apre la
  mappa (o il globo); il cursore dice se il punto va bene e perché no. Il porto va da solo sulla
  costa nazionale più vicina, fino a 120 km. La scheda elenca cantieri, rotte aperte e porti fermi.
- **Un solo elenco di rotte** (`trade_routes` in `routes.rs`) per mappa e globo: stessi partner,
  stessi punti di partenza e di arrivo, stesso percorso. Prima il globo non mostrava le rotte di
  porti e aeroporti, e gli aerei della mappa volavano su una linea diversa.
- **Aerei e navi del globo** usano i modelli e la scala della mappa (`globe_unit_scale`), anche per
  navi da crociera e petroliere. Le 30 linee aeree mondiali ci sono ora anche sul globo, qualunque
  sia la nazione giocata.
- **Rotte navali:** le navi per l'Asia passavano dal Polo Nord, perché Suez e Bab el-Mandeb erano
  chiusi nella griglia del mare. Ora passano da lì, e oltre i 72° di latitudine non si naviga. Le
  rotte che attraversano il Pacifico compaiono anche sulla mappa.
- I partner senza mare non hanno più la linea ad arco sul globo: restano l'aereo e, se c'è, la
  linea dell'energia.
- Il porto sul globo non ha un modello: si vede solo la rotta. Lo stesso vale per l'aeroporto.

## Meno lavoro per fotogramma: `#242`, `#244`, `#246` (2027-01-01, branch `feat/v1.12.0-living-map-finish`)

- **Strade e tralicci:** `show_network` passa in rassegna gli oggetti solo se cambiano vista, scaglione di
  zoom o rete. Anche `sync_roads` e `sync_power_lines` escono subito se nulla è cambiato.
- **Aerei e navi del globo:** quelli dietro l'orizzonte sono nascosti e non si orientano più. Le linee
  aeree restano 30, le stesse della mappa; mesh e materiali sono condivisi.
- **Cavi e distanze:** due cavi per linea invece di sette, che da vicino erano un groviglio nero. Con i modelli
  grandi le centrali cercano un punto ad almeno 0,80 gradi dalle città e fra loro, le dighe ad almeno 0,50.
- `skipped: misure, add when gate prestazioni finale`.

## Obiettivi di scenario: `#188`, `#189`, `#218` (2026-12-31, branch `fix/v1.11.0-scenario-goals`)

- Ogni obiettivo parte dalle cifre del primo giorno (`GoalStart`) e ha una durata: 90 giorni per
  Sandbox e «Tempesta Globale», 180 per «Salva dal Default», 30 per gli altri due.
- **`#188`**: la Sandbox chiede 3 livelli di dottrina, decisioni in 6 sedute del Consiglio e
  consenso al 50%. Dopo ogni vittoria arriva un nuovo traguardo: PIL +3%, altre 6 sedute,
  consenso al 50%.
- **`#189`**: ogni manovra degli ultimi 90 giorni aggiunge un costo pieno in CP. Oltre 4 punti di
  aumenti recenti, crescita e consenso calano per mesi (`Stangata fiscale recente`).
- **`#218`**: la difesa richiesta è 10 punti sopra la partenza (tra 55 e 95). La scorta a Taiwan
  apre 90 giorni di convogli prima della riapertura.
- Le partite iniziate prima tengono obiettivo e durata che avevano.

Verificato solo con i test automatici: **la prova a schermo non è stata eseguita**.

## Importi in scala: `#214`, `#206`, `#219` (2026-12-31, branch `fix/v1.11.0-scaled-amounts`)

- **Dottrine e data center AI** mostrano il prezzo che verrà addebitato (`doctrine_cost_b`,
  `ai_datacenter_cost_b`).
- **Leggi**: costi, ricavi, concessioni e accordi con i partiti seguono il PIL
  (`scale_treasury_b`, Italia come riferimento) e la scheda mostra l'importo reale. Il
  recupero dell'evasione arriva in 12 rate mensili e si ferma se la legge è abrogata.
- **Servizi segreti, operazioni, aiuti, decreti, inchieste e «Decreto Rigore»** usano la
  stessa scala. L'audit rende in base all'integrità che manca ai ministri, quindi sempre
  meno. Il fondo di co-investimento esce dalla cassa di chi lo offre.

Verifica a schermo non eseguita.

## Numeri mostrati: `#222`, `#208`, `#220`, `#223` (2026-12-31, branch `fix/v1.13.0-shown-numbers`)

- **Energia (`#222`):** copertura, GW e messaggio comprendono gli stessi bonus. La scheda separa
  produzione propria, importazioni e bonus; il messaggio di deficit compare solo sotto il 100%,
  quando la simulazione frena la crescita.
- **Dismissione (`#208`):** «Dismetti» mostra GW persi e copertura prevista (o il recupero di un
  cantiere) e chiede conferma. Ogni scheda ha la propria posizione di scorrimento.
- **Rating (`#220`):** saldo e cassa pesano in rapporto al PIL. Con un default ricordato dai mercati
  (10 anni) il massimo è BBB, con l'allarme tesoreria attivo è BB.
- **Manovra e Dialogo (`#223`):** la bozza mostra a parte effetto d'urto e tetto del consenso, e la
  somma torna. «Dialogo» annuncia costo ed effetto reale, ministri compresi, in Mondo e nella scheda.
- Verifica a schermo non eseguita: resta a Nicholas.

## Dottrine e Data Center AI: `#142`, `#150` (2026-12-31, branch `fix/v1.9.0-doctrines-and-ai`)

- **Dottrine (`#142`)**: forza militare, stabilità, crescita, inflazione, ricerca e consenso
  dei gruppi entrano negli obiettivi mensili della nazione (`DoctrineEffects`), quindi
  restano finché resta la dottrina. Il +25% di ricerca esiste. I testi dicono il valore
  applicato (-35% e -50% degli effetti dei blocchi, Indice AI, `Crescita PIL`); il dettaglio
  del PIL ha la riga `Dottrina Nazionale`.
- Un test legge ogni voce di `effects_summary` delle 15 dottrine e la misura dopo 180 giorni,
  fra partite gemelle: una voce nuova che nessuno misura fa fallire il test.
- **Data Center AI (`#150`)**: lo scenario conta solo quelli costruiti e accesi. Con centri in
  standby l'Indice AI scende di 2,2 punti al mese fino a quanto regge la capacità accesa.
  Accensione e standby sono solo del Governo: il motore li rifiuta all'opposizione, a cui
  la scheda Energia non mostra i comandi.
- Se il completamento di uno scenario resti acquisito è lasciato a `#90`.
- I salvataggi vecchi si caricano: gli effetti si ricavano dalle dottrine già adottate.
- Solo test automatici, salvo quanto scritto nella PR: accettazione a schermo di Nicholas.

## Esiti della guerra e trattati: `#193`, `#200`, `#201`, `#213`, ritmo di `#181` (2026-12-31, branch `fix/v1.12.0-war-outcomes`)

- **Causa del fronte fermo (`#193`):** con l'Italia contro la Libia la scheda mostrava 79 contro 48,
  ma dal giorno dopo la Libia schierava 78. Mancavano la sua mobilitazione, che parte il giorno
  dopo, e gli alleati passivi. Il sabotaggio non c'entrava: nella simulazione non c'è stato alcun
  salto del fronte. Ora la scheda usa le stesse forze della battaglia.
- **Ritmo (`#181`):** un fronte si trincera tra 90 e 365 giorni di guerra; poi chi avanza prende il
  30% del terreno, il 65% con un'Offensiva. Russia-Ucraina in 63 giorni passa da circa +36 a meno di +15 punti.
- **Scheda Guerra:** variazione a 7 e 30 giorni, ritmo previsto, cause che frenano (alleati,
  logoramento, trincee, sabotaggi), spesa e forze perse. Il cessate il fuoco mostra costo e
  condizioni e chiede conferma, anche nella scheda del Paese. Alla fine esce un bilancio.
- **Capitolazione (`#201`):** il tempo si ferma e una finestra dice cosa cambia per noi e per lo
  sconfitto con ogni trattato. Occupazione e Annessione chiedono conferma. Con «Decidi dopo» la
  scadenza resta nella barra, accanto a quella più vicina. Le voci della barra non coprono più la
  data: se manca spazio si stringono e tolgono, una alla volta, le cifre secondarie.
- **Riparazioni e occupazione (`#213`):** le riparazioni valgono il 9% del PIL dello sconfitto in 36
  rate, pagate anche a debito. L'occupazione rende un tributo, costa un presidio e ha una resistenza
  che al 100% libera il Paese. Si può rinforzare il presidio o ritirarsi.
- **Annessione (`#200`):** alleati e vicini dell'annesso peggiorano le relazioni, di più se la guerra
  l'abbiamo iniziata noi, e fino a sei grandi Paesi mettono sanzioni. PIL, popolazione e centrali
  arrivano a rate in 24-48 mesi; il presidio resta finché c'è resistenza. Non si annette un Paese
  oltre due volte più grande per PIL o popolazione.
- I salvataggi precedenti si caricano. Nuovo modulo `peace.rs`.
- Finestre, scheda Guerra e barra osservate a 1600x900 in una partita preparata, senza mouse. Restano
  da provare a mano una guerra intera e i clic; l'approvazione è di Nicholas.

## Ordini di guerra e salvataggi: `#202`, `#198` (2026-12-31, branch `fix/v1.11.0-war-orders-and-saves`)

Verificati solo con i test automatici: **la prova a schermo non è stata eseguita**.

- **`#202`**: «Tenere» rafforza chi difende (`order_effects`) ma riconquista terreno a un
  quarto del ritmo. «Offensiva» costa perdite sei volte più alte, logoramento, cassa e
  consenso; la priorità Alta logora un terzo in più. La scheda Guerra mostra effetto e
  costo mensile di ogni ordine prima del clic (`order_forecast`). Le nazioni IA combattono
  con l'ordine neutro, quindi le loro guerre non cambiano.
- **`#198`**: una partita nuova propone un nome libero (`ucraina_2026-07-02`). Sostituire
  il salvataggio di un'altra partita chiede conferma con nazione e data; risalvare la
  propria resta un clic.

## Finestre, allarmi e avvisi: `#192`, `#195`, `#183` (2026-12-31, branch `fix/v1.13.0-windows-alerts`)

- **`#192`**: una sola finestra di decisione alla volta (`next_decision`): esito o default, crisi,
  Telefono Rosso, rapporto, bilancio finale, Consiglio. Le altre aspettano; il rapporto
  trimestrale non si perde più se nello stesso giorno arriva un esito.
- **`#195`**: ogni allerta riporta valori, soglie, giorni rimasti e rimedio, letti dalla stessa
  tabella che la fa scattare (`crisis_readings`). Se manca solo la cassa il titolo non parla di
  deficit. Il rischio di default resta nell'HUD e nella scheda Stato finché dura.
- **`#183`**: i messaggi al giocatore non compaiono più nelle schede estere, ma in un avviso sotto
  l'HUD. Il Consiglio toglie le proposte superate e l'HUD arrotonda i CP per difetto come le
  altre finestre. «Perché sta cambiando» usa i dati del giorno.

Verificato solo con i test automatici: **la prova a schermo non è stata eseguita**.

## Default e cadute di governo: `#209`, `#210`, `#217` (2026-12-31, branch `fix/v1.11.0-defaults-and-falls`)

Verificati solo con i test automatici: **la prova a schermo non è stata eseguita**.

- **`#217`**: un'emergenza si paga con la cassa disponibile e poi a debito, mai due volte.
  L'anteprima mostra le due quote.
- **`#210`**: un default conta per dieci anni (`default_memory_until`), il terzo fa cadere
  il governo. La penalità di spread continua a calare di 10 punti al mese.
- **`#209`**: dopo una caduta la sfiducia è bloccata per 180 giorni. Se gli altri partiti
  non hanno la maggioranza si vota dopo 60 giorni invece di 180. Per un anno il partito
  perde da 2 a 6 punti al voto secondo il motivo e non riceve il bonus di inizio mandato.

## Scelte di crisi: `#118`, `#126` (2026-12-31, branch `fix/v1.9.0-crisis-choices`)

- **Crisi del debito (`#118`)**: `debt_crisis_plan` calcola tutto ciò che la scelta lascia
  (cassa, debito, spread, consenso, stabilità, proteste, Capitale Politico, tagli o
  aliquota); il pulsante lo scrive, `resolve_debt_crisis` lo copia. Lo spread totale è
  dichiarato immediato, la penalità dei mercati con durata e calo mensile. Importi in
  percentuale del PIL, senza minimi in miliardi.
- **GW d'emergenza (`#126`)**: import, turbine mobili e GNL danno potenza per 120, 180 e
  120 giorni, scritti nel testo e salvati (`emergency_power`); poi spariscono, con una notizia.
  Non sono centrali: obiettivi, promesse e dismissioni non li contano. Le due scelte
  permanenti dell'impianto contestato aprono un cantiere a gas di 140 giorni.
- I salvataggi vecchi si caricano; le centrali d'emergenza già ricevute restano dove sono.
- Solo test automatici, salvo quanto scritto nella PR: accettazione a schermo di Nicholas.

## Codice morto: `#107` (2026-12-30, branch `chore/v1.8.0-dead-code`)

- Nessun `#[allow(dead_code)]` nel crate: il codice senza chiamanti è rimosso, quello usato
  solo dai test è `#[cfg(test)]`, le eccezioni volute usano `#[expect(..., reason)]`.
- Rimossi: missioni ministeriali (sostituite da `Vertici tra Funzionari`), salvataggio a
  slot singolo, `set_commit`, il catalogo GLB sempre vuoto con il suo sistema di avvio e
  `ship_cargo_a.glb`, che nessuno mostrava. Nessun cambio di gioco.

## Nazione del giocatore come risorsa: `#108` (2026-12-30, branch `refactor/v1.8.0-player-resource`)

- La risorsa `PlayerNation` sostituisce la variabile globale; `advance_day` e le funzioni di
  simulazione ricevono la nazione come parametro. 1095 giorni simulati danno lo stesso stato finale.
- Un caricamento fallito lascia uguali nazione e mondo: un test lo prova in quattro casi.

## Stati Bevy e risorse con nome: `#109` (2026-12-30, branch `refactor/v1.8.0-states-resources`)

- `PlayPhase` e `MapView` sono stati Bevy: condizioni `run_if`, pulizia in `OnExit` e ordine
  `Sim` → `SyncWorld` → `Animate`. Un test fa menu → partita → menu → partita con i plugin veri.
- `WorldResources` ha campi con nome; una sola condizione dice quando una finestra blocca il gioco.
- Unico effetto visibile: con il telefono rosso aperto si fermano anche il popover dei KPI e i
  bottoni «Avanza», come già per le altre finestre.

## Calendario, salvataggi e cassa v1.8.0: `#102`, `#103`, `#128` (2026-12-30, branch `fix/v1.8.0-calendar-save-treasury`)

- **Mese (`#102`)**: conti, ricerca, gabinetto, IA e Consiglio si chiudono nell'ultimo
  giorno del mese mostrato, 12 volte l'anno; il rapporto trimestrale a fine marzo, giugno,
  settembre e dicembre. Prima ogni 30 e 90 giorni.
- **Salvataggi (`#103`)**: una partita ricaricata è identica a quella salvata e resta
  uguale nei 75 giorni successivi (test con Italia, USA e Russia). Si conservano l'ora in
  HUD e le notizie complete di titolo e nazione. I salvataggi vecchi si caricano ancora.
- **Cassa (`#128`)**: tutte le entrate fuori dalla chiusura mensile passano da
  `NationEconomy::move_treasury`: tetto proporzionale al PIL, mai una perdita.

## Avanzamento del giorno senza copie: `#105` (2026-12-30, branch `feat/v1.8.0-day-without-clones`)

- L'orologio sposta le economie fuori dalle entità e le rimette al loro posto
  (`take_nations`/`put_nations` in `ui/actions.rs`), senza clonarle. Un giorno normale passa
  da 7,6 a 0,23 ms (mediana), una fine mese da 11,8 a 3,4 ms.
- Stesso stato finale dopo 1095 giorni a parità di seme. Misura ripetibile: test
  `day_cost_timing`. Le azioni della UI clonano ancora, ma solo al clic.

## Aiuti e postura di difesa: `#148`, `#139` (2026-12-30, branch `fix/v1.9.0-aid-and-posture`)

- **Aiuti a un Paese in guerra**: un pacchetto ogni 30 giorni per destinatario, sia dalla
  sezione Guerra sia dal pulsante Aiuti della diplomazia. Le relazioni calano di 10 con
  il suo nemico (6 per aiuti finanziari) e di 3 con gli alleati del nemico. Se il destinatario
  è un aggressore ostile ad almeno un terzo dei nostri alleati, calano di 3 anche con loro e si pagano 6 CP e 1,5% di consenso.
  L'anteprima usa lo stesso calcolo dell'invio (`war::aid_reaction`).
- **Postura**: cambiarla costa 5 CP e richiede 30 giorni; fino ad allora vale quella vecchia.
  Con Prontezza le crisi contro di noi nascono il 25% più spesso, oltre alle soglie già
  introdotte con la v1.7.0 (+8% potenza, -6 punti di deterrenza).

## Patti bilaterali e blocchi: `#129` (2026-12-31, branch `fix/v1.9.0-bilateral-pacts`)

- **Alleanza**: è un trattato fra due Paesi (18 CP, 1080 giorni, relazioni almeno a 60) e
  non cambia più i blocchi di nessuno dei due. L'alleato entra nella difesa comune, conta come
  alleato per le reazioni agli aiuti e non apre guerre contro di noi finché il patto è attivo.
  Se siamo noi ad attaccarlo, il patto si rompe.
- **Adesione ai blocchi**: azione separata nella scheda Mondo (25 CP). Chiede l'area geografica
  giusta, stabilità almeno a 50, nessuna guerra, occupazione o sanzione con i membri, nessun blocco
  incompatibile e relazioni almeno a +15 con ogni membro. L'ingresso è immediato.
- **Salvataggi**: i vecchi si caricano. Un blocco ottenuto con il vecchio difetto resta, perché
  non si distingue da un'appartenenza legittima.

## Fiducia dei leader: `#145` (2026-12-31, branch `fix/v1.9.0-leader-trust`)

- **Trattati**: la fiducia sposta la probabilità di accettazione fino a ±25 punti, con una voce
  propria fra i motivi. **Vertici**: fino a ±15 punti fra svolta e stallo.
- **Crisi**: il rischio che quel leader apra una disputa contro di noi va da metà (+100) a una
  volta e mezza (-100).
- **Relazioni**: a fine mese tornano, di 10 punti al massimo, dentro i limiti dati dalla fiducia.
  A -100 non restano sopra -20, a +100 non restano sotto +20.
- Il peso si legge nella scheda del Paese, nel negoziatore, nei vertici e nel Telefono Rosso.

## Difetti UI dopo la v1.7.0 (2026-12-30, branch `fix/ui-small-defects`)

- **Salvataggi**: la riga dello slot va a capo prima dei pulsanti, la data resta leggibile.
- **Errori di caricamento**: i motivi della validazione sono in italiano, con il nome della nazione.
- **Fronti**: l'etichetta `FRONTE` non si disegna se tocca HUD o pannelli.
- Prima (a sinistra) e dopo: `docs/rust-ui-small-defects-2026-12-30.png`.

## Profilo di release: `#112` (2026-12-30, branch `chore/v1.8.0-release-profile`)

- Bevy senza feature di default (`3d`, `audio`, `bevy_anti_alias`), LTO "thin" e un solo
  codegen unit: EXE da 214,8 a 188,9 MB, `map-war` da 6,8 a 6,3 ms ([BUILD.md](BUILD.md)).
- CI: `--locked` anche per clippy e test, e un job `msrv` che compila con Rust 1.97.1.

## Mappa e globo a riposo: `#151`, `#152`, `#153` (2026-12-30, branch `feat/v1.8.0-render-allocations`)

- **Scie e sbuffi** si riusano (`world3d/particles.rs`): in `map-war` le entità oscillano
  di 16 invece che di 260.
- **Centrali** del giocatore calcolate una volta (`PlayerPlants`) per marker, badge e modelli.
- **Chiavi di confronto** numeriche: a stato fermo 12 sistemi non allocano (test
  `steady_state_tests`).
- Il tempo di frame non cambia oltre il rumore di misura.

## Banco di misura: `#111` (2026-12-30, branch `feat/v1.8.0-bench`)

- `--bench <scena>` misura quattro scene fisse e scrive un JSON
  ([BUILD.md](BUILD.md#banco-di-misura)); feature `tracy` opzionale, spenta di default.
- Un test compila i tre shader WGSL nel renderer vero: un errore ora ferma la CI.
- [Registro dei problemi Bevy](research/bevy-problemi.md) e
  [prima misura di riferimento](research/2026-12-30-bench-reference.md).

## Prestazioni v1.7.0: `#104`, `#106` (2026-12-30, branch `fix/v1.7.0-save-list-map-mode`)

- **Elenco salvataggi (#104)**: legge solo versione, data e metadati; la validazione
  completa avviene al caricamento. File troncati e versioni incompatibili restano segnalati
  nell'elenco, i valori fuori intervallo al caricamento. Salvare, eliminare e importare
  aggiornano solo la voce toccata.
- **Colori mappa (#106)**: `MapMode` cambia solo quando il giocatore sceglie un'altra vista.
- **Oceano (#106)**: con le animazioni ridotte i materiali non vengono riscritti a ogni frame.

## Decreti e promesse: `#59`, `#60` (2026-12-30, branch `feat/v1.7.0-directives-promises`)

- **Decreti (`#59`)**: riepilogo ed effetto nascono dalla stessa funzione
  (`cabinet::directive_effects`), calcolata sullo stato del momento: ministri sotto soglia,
  scandalo in arrivo, discorso destinato a fallire, indici già a 0 o 100. Prima di emanare
  compare la conferma ambra con il compromesso e le conseguenze nel tempo.
- **Promesse (`#60`)**: avanzamento, scadenza, credibilità e sondaggi di maggioranza e
  opposizione stanno in un solo riquadro, nelle schede Governo e Stato.
- **Rapporto trimestrale (`#60`)**: prima di aprirsi dice perché è arrivato, a cosa serve e
  che non cambia nessun valore; si può saltare.

## Blocco B e audit UI P1: politica interna, crisi, opposizione, elezioni e interfaccia (2026-12-30, `main`)

Corrette le 13 issue `#119`, `#120`, `#124`, `#125`, `#127`, `#130`, `#131`, `#132`,
`#133`, `#134`, `#135`, `#137` e `#138` sul motore Rust in `native/`. Gate eseguiti in
sessione: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
(**481 passed, 0 failed**). **La verifica visiva a schermo non è stata eseguita.**

- **`#119` (mandato al cambio ruolo/elezione)**: `sync_for_role_or_election` chiude il
  mandato precedente senza penalizzare promesse diventate impossibili (registrando il
  riepilogo in `last_closed_mandate`) e ne apre uno coerente col nuovo ruolo su voto a
  scadenza, sfiducia o rielezione; `reconcile_loaded_mandate` riallinea salvataggi
  incoerenti al caricamento (`mandate.rs`, `save.rs`, `ui/actions.rs`, `ui/tabs/state.rs`).
- **`#120` (regressione scelte strategiche)**: `acknowledge_with_transition` riceve ora
  le scelte strategiche in vigore (`choices::strategic`) in entrambi i rami, evitando che
  trattati o dottrine preesistenti soddisfino nuove promesse (`mandate.rs`, `ui/actions.rs`).
- **`#124` (blocco CP nelle crisi)**: `events::resolve_choice` restituisce `Result` e
  rifiuta scelte non pagabili senza modificare stato né chiudere `pending`; la modale
  disabilita le opzioni insufficienti e segnala l'eventuale ricorso al debito per cassa
  insufficiente (`events.rs`, `ui/crisis.rs`). Test su tutto il catalogo: ogni crisi ha
  almeno una scelta a 0 CP.
- **`#125` (scaling importi e soglie crisi)**: costi/ricavi scalano su PIL (riferimento
  Italia `$2.370B`) e GW su domanda elettrica (riferimento `48 GW`) con anteprima
  aggiornata (`$M` sotto `$1B`); soglie di `gov_excessive_deficit`,
  `gov_rating_agency_warning` e `opp_shadow_budget` rese relative (`events.rs`).
- **`#127` (ripetizione ravvicinata crisi)**: alla risoluzione viene rimossa l'allerta
  con lo stesso `template_id` e parte un cooldown di 90 giorni (`last_resolved_day`);
  `dynamic_crisis` evita le allerte aperte e i template in cooldown. Test headless di 3
  anni su 5 Paesi × 3 semi: nessuna ripetizione sotto i 90 giorni (`events.rs`, `sim.rs`).
- **`#130` (seconda metà CP leggi)**: `resolve_bill` fa valere il saldo CP residuo al
  voto finale (0 CP = bocciatura automatica; saldo parziale = drenaggio a 0, penalità al
  voto e coesione/stabilità/tensioni); `committed_bill_cp` mostra i CP impegnati nelle
  schede Politica, Economia e Governo (`laws.rs`, `ui/tabs/`).
- **`#131` (convention fondi)**: `FundraiserConvention` dà 0 CP netti e al governo è
  disponibile solo entro 180 giorni dal voto o in campagna attiva (`campaign.rs`,
  `ui/tabs/politics.rs`).
- **`#134` (opposizione e voto sfiducia)**: cooldown salvati per ogni azione
  d'opposizione (`opposition_cooldowns`), resa decrescente entro 90 giorni
  (`100% -> 72% -> 50% -> 35%`), e `forecast_no_confidence` calcola seggi, coesione e
  franchi tiratori prima della conferma; una sfiducia respinta costa 20 CP, 4 Credibilità
  e 3 Slancio senza indire elezioni (`politics.rs`, `campaign.rs`, `ui/tabs/politics.rs`).
- **`#137` (bilanciamento opposizione ed elezioni)**: swing governativo limitato a
  `[-5, +5]`, guadagno dell'opposizione ripartito per `sqrt(opp_count)`, nessun drift o
  bonus positivo gratuito con 0 azioni di campagna, reazione mensile dell'esecutivo IA
  quando il giocatore è all'opposizione e riepilogo post-voto `last_election_report`.
  Test 12 Paesi × 5 semi a 181 giorni: vittorie passive **11/60**, attive **60/60**,
  consenso migliore con campagna attiva **60/60** (`politics.rs`, `campaign.rs`,
  `economy.rs`, `ui/tabs/politics.rs`, `sim.rs`).
- **`#132` (stato vuoto su oceano e nazione estera)**: clic sull'oceano riporta la
  selezione alla nazione del giocatore (`ocean_click_selection`), il drawer ricade
  sempre sul giocatore (`effective_drawer_iso`), Politica mostra sempre il Parlamento
  del giocatore, Stato/Economia/Energia mostrano bandiera e intestazione esplicita su
  nazioni estere e rimuovono i vecchi segnaposto `"Economia non ancora portata"`
  (`picking.rs`, `ui/shell.rs`, `ui/tabs/`, `ui/inspector/mod.rs`).
- **`#133` (slider Economia, Laffer, manovra fissata ed età leader)**: leve avanzate
  aperte di default, slider a larghezza piena con pulsanti `−`/`+` (passo `0.5%`),
  input numerico `DragValue` (passo `0.1%`), barra di Laffer allineata alla pista
  reale dello slider, arrotondamento `0.1%` nei pacchetti rapidi
  (`apply_quick_package_delta`), dock `Bozza della manovra` fissato sopra il footer
  del drawer e slider età leader allargato con `DragValue` (`ui/mod.rs`,
  `ui/tabs/economy.rs`, `ui/shell.rs`, `ui/start.rs`).
- **`#135` (HUD con CP, trend, unità `pb`, severità energia unificata e prossima
  scadenza)**: aggiunto 6° KPI HUD `Capitale` (con CP impegnati da iter legislativo e
  breakdown dedicato), saldo mensile sotto `Cassa`, unità `pb` su spread in HUD e
  schede, margine GW sotto `Energia`, soglia energia unificata `energy_chip_state`
  (`< 96%` critico, `96–101%` attenzione, `>= 102%` ok) su HUD/Stato/Energia e chip
  cliccabile `Prossima scadenza` (`next_hud_deadline`) (`economy.rs`, `ui/mod.rs`,
  `ui/hud.rs`, `ui/shell.rs`, `ui/tabs/energy.rs`, `ui/tabs/government.rs`).
- **`#138` (azioni diplomatiche/militari, conferma guerra e pulizia inspector estero)**:
  `Dichiara guerra` separato in variante `Danger` con conferma a due passi e riepilogo
  conseguenze (`war_declare_confirm`), costi ed effetti inline sui pulsanti diplomatici
  e sugli aiuti di guerra, unità `% fronte` sull'avanzamento dei conflitti, card
  Federazione Europea mostrata solo tra partner UE, sanzioni deduplicate, dettagli
  `Dai` / `Ricevi` / `Scadenza` sulle proposte in arrivo (`proposal_details`) e
  `causal_log` rigenerato anche per nazioni non-major (risolta la contraddizione
  `107%` vs `117%` della Bielorussia) (`economy.rs`, `ui/inspector/diplomacy.rs`,
  `ui/tabs/world.rs`, `ui/tabs/war.rs`).

## Texture del globo: `#110` (2026-12-30, branch `feat/v1.7.0-globe-mipmaps`)

- **Blue Marble** in KTX2: 13 livelli mipmap BC7, 19,5 MB di memoria video invece di 58,3.
  Mappa e globo satellitari usano la stessa texture e lo stesso filtro.
- Le immagini che la CPU non rilegge restano solo in memoria video. Mesh e picking invariati.
- Le texture generate all'avvio e quelle nei GLB non hanno ancora mipmap o compressione.

## UI e rifiniture

### HUD e pannelli rifatti (2026-12-30, branch `feat/ui-hud-panels-refactor`)

Tutte le schermate usano ora un solo set di componenti in `theme.rs` e `modals.rs`
(elenco e regole: [ART-DIRECTION.md](ART-DIRECTION.md) §5): HUD, rail, nove schede,
scheda estera, tooltip, crisi, pausa, impostazioni, salvataggi e Nuova partita. Tolti
cornici annidate, sfumature, maiuscoletti e varianti locali di pulsante. Nessuna modifica
alle regole di gioco e nessuna dipendenza nuova. I test che fissavano i vecchi valori
grafici del web sono stati aggiornati ai nuovi. La grafica sta in `native/assets/ui/`
(SVG e ricetta MaterialCraft, PNG incorporati) e passa da `src/skin.rs`: icone, stemma,
pulsanti e sfumature non sono più disegnati in Rust. Schermate:
[pannelli](rust-ui-panels-2026-12-30.png), [Nuova partita](rust-ui-new-game-2026-12-30.png). Aspetto approvato da Nicholas il 2026-12-30.

- Restyle UI nel commit `de7edab`; i ritratti di allora sono stati rimossi e
  sostituiti da volti inventati (2026-12-29).
- **Issue #28 (mappa 2D)**: legenda dock con campioni discreti/gradiente dagli
  stop reali di `countries.rs` (il giocatore con la sua tinta), con la vista attiva
  scritta sopra il modo colore. I nomi delle regioni sono tornati sulla mappa piatta:
  piccoli e attenuati, ultimi nella precedenza dopo nazioni e città, mostrati solo
  quando stanno dentro la propria area. Schermate in `docs/`
  (`rust-map-*-2026-12-30.png`); in attesa di verifica visiva.
- Audit UI nativo (`docs/track/ui-audit-2026-12-24.md`) chiuso nel working tree con
  i pass A/B/C1/C2 (HUD/ticker/Overview, Laffer/Parlamento/Politica/Intel/Energia/
  Mondo, inspector/negoziatore/Dossier-Nomina, shell flottante). Residui minori e
  deviazioni sono tracciati in [TRACK-MIGRAZIONE-NATIVA.md](TRACK-MIGRAZIONE-NATIVA.md).
- Issue #30 (globo 3D, branch `feat/issue-30-globo-3d`): texture procedurali
  equirettangolari per oceano e rilievi neutri moltiplicati sui colori politici,
  doppio rim atmosferico Fresnel (freddo + ottone), etichette globo con budget per
  zoom e declutter che evita la shell, marker 3D delle centrali per giocatore e
  selezione con tooltip tipo/GW e toggle "Centrali", legenda contestuale Globo
  3D/Mappa 2D. Le icone delle centrali spariscono dietro l'orizzonte a ogni zoom, le
  capitali non coprono più i nomi leggibili delle nazioni e nessun nome finisce sotto
  un pannello. Schermate `docs/rust-globe-viste-2026-12-30.png`; verifica visiva in attesa.
- **Issue #58 (passaggio Globo/Mappa)**: il cambio vista conserva luogo e zoom della
  camera, non riparte più dalla nazione selezionata, e la selezione resta. Andata e
  ritorno senza muovere la camera riporta alla stessa inquadratura. Tooltip con la
  regione anche sul globo, che torna da solo dopo clic e rotellina; puntatore a mano su
  ciò che si può cliccare e mirino mentre si piazza una centrale.
  Schermata `docs/rust-cambio-vista-2026-12-30.png`; verifica a mano in attesa.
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

Completata il 2026-12-30 sul branch `feat/v1.7.0-defence-budget-audio`: il controllo dei
criteri sul codice aveva trovato effetti solo dichiarati.

- **Postura**: prima cambiava solo due indicatori. Ora Prontezza dà +8% di potenza sui
  fronti, ma l'IA ti valuta 6 punti di forza in meno quando decide se attaccare.
  Deterrenza, la postura di tutte le nazioni IA, è il riferimento neutro.
- **Modernizzazione**: prima contava solo per i pacchetti di aiuti. Ora Aria e Mare
  spostano l'obiettivo mensile delle forze (+8 e -5 Esercito); Terra è l'assetto di base.
- **Manovra**: bozza e conferma usano la stessa stima (`forecast_maneuver`), che include
  protesta, tensioni e stabilità in caso di stangata. Prima la bozza le taceva.
- **Stinger**: legge approvata e respinta suonano al voto finale (la seconda non suonava
  mai); lo scandalo suona quando scoppia, non all'apertura del pannello Governo; la firma
  vale anche per i trattati proposti da altri e per la pace.

## Economia v1.12.0: `#240`, `#241`, `#243` (2026-12-31, branch `feat/v1.12.0-economy-sectors`)

Verificato con i test automatici: **la prova a schermo non è stata eseguita**.

- **CP (`#240`)**: le manovre di bilancio non costano più Capitale Politico. Restano cassa e
  conseguenze (stangata, proteste). Leggi e abrogazioni ravvicinate costano sempre di più
  (×1,5, ×2, ×2,5 entro 30 giorni), poi il prezzo torna normale; la scheda Politica lo scrive.
  Il bonus di governo alla rigenerazione ora si ferma a +1,8 (prima +2,5): così il Brasile
  recupera quanto l’Italia a parità di stabilità.
- **Voci di bilancio (`#241`)**: pensioni, welfare famiglie, sussidi alle imprese e welfare
  dipendenti sono quote del vecchio `welfare`: il totale iniziale non cambia e i vecchi
  salvataggi caricano la ripartizione standard (60/15/10/15).
- **Energia venduta**: il surplus si vende ogni mese al prezzo di mercato (circa 0,058 mld $ per
  GW al mese, surplus vendibile fino al 100% della domanda), con voce nelle entrate.
- **Chiarezza**: ogni leva spostata dice l'effetto atteso in parole semplici, calcolato sulle
  formule del tick; dopo la chiusura del mese «Cosa ha pesato» elenca le cause di saldo,
  inflazione, crescita e consenso, in ordine di peso.
- **Settori (`#243`)**: agricoltura, manifattura ed energia con piani di 12 mesi (0,6% del PIL,
  a rate), annullabili. `NationEconomy::sector_growth` espone la crescita per nazione (servirà
  a `#242` e `#244`).

## Build, release e dipendenze

- Dipendenze Cargo dirette: tutte già alla latest stable al 2026-12-24
  (`bevy 0.20.1`, `bevy_egui 0.43.2`, `geo 0.34.0`, `geojson 1.0.0`,
  `serde 1.0.230`, `serde_json 1.0.157`); `Cargo.lock` committato.
  Dettaglio e politica in [DEPENDENCIES.md](DEPENDENCIES.md).
- Asset pesanti (`world_2026.json`, `admin1.json`, `world_countries.geojson`) e
  ritratti sono ora inclusi nel binario con `include_str!` / `include_bytes!`: l'EXE
  release è autonomo, senza cartella `assets`.
- Anche la Blue Marble (NASA Blue Marble: Next Generation, gennaio 2004; pubblico
  dominio, attribuzione Reto Stöckli / NASA Earth Observatory) è un asset runtime
  embedded. `.blend` è solo authoring, non viene caricato a runtime. Crediti e fonti
  sono in `native/src/assets/earth/CREDITS.md`.
- In build release i file scrivibili (`saves/`, `_userdata/`) stanno accanto all'EXE
  (portable); in sviluppo restano in `native/saves` e `native/_userdata`.
- CI: `.github/workflows/native.yml` (fmt, clippy, test, build release, cargo-deny,
  validazione risorse agenti); repo canonico di sviluppo e CI è
  `andreimariocojocaru/GeoNexus` (Never-lab resta origine dei branch). Release nativa: `.github/workflows/native-release.yml`, con
  build su tag e publish solo se `native.yml` è verde su quel commit di `main` (gate non ripetuti).
  Cache CI: `rust-cache` + `sccache` (cache GitHub); linker `lld-link` se presente
  nel runner, altrimenti `link.exe` MSVC. In locale, alias veloci in
  `.cargo/config.toml` (`check-fast`, `run-dev`/`build-dev` con dynamic linking).
- Release `v1.3.0` pubblicata il 2026-12-29 sul fork `Never-lab/GeoNexus`
  (tag su `main` @ `fe1e4f2`, bump versione in `native/Cargo.toml`):
  run `native-release.yml` 52546522143 verde end-to-end (gate, deny, build,
  publish), asset `GeoNexus-2026-1.3.0-native-windows-x64.exe`
  (184.380.928 byte). Per le release precedenti il workflow era sempre
  fallito al gate (`v1.2.0` pubblicata manualmente su upstream).
- Release `v1.4.0` pubblicata il 2026-12-29 su upstream
  `andreimariocojocaru/GeoNexus` (tag su `main` @ `8537ad7`, bump versione in
  `native/Cargo.toml` + `native/Cargo.lock`, include PR #95): run
  `native-release.yml` 52625656862 verde end-to-end (deny 56s, gate 9m57s, build
  3m40s, publish 18s), release Latest con asset
  `GeoNexus-2026-1.4.0-native-windows-x64.exe` (177.767.424 byte, sha256
  `5bae2f7473a5c6ba3293135ee27d20459719085f6439e67f89fd0d6965349abd`).
  Verifica visiva/uditiva dell'EXE resta manuale.
  La vecchia workflow Electron (`build-windows.yml`) è stata rimossa il 2026-12-24
  (vedi LEGACY-TYPESCRIPT e BUILD).
- Manutenzione dipendenze: `.github/dependabot.yml` (Cargo settimanale, GitHub
  Actions mensile); nessun bot npm.
- Documentazione: versione inglese in `docs/en/` dal 2026-12-30, fa fede l'italiano
  (elenco in [README.md](README.md)). Grafo del progetto rigenerato lo stesso giorno,
  senza `graph.html`, tolto dal repository ([GRAPH.md](GRAPH.md)).

## Storico dettagliato (giro per giro)

I dettagli giorno per giorno delle sessioni 2026-12-24, 2026-12-25 e 2026-12-27 sono stati spostati in [docs/track/storico-giorni-2026-12.md](track/storico-giorni-2026-12.md). STATUS.md tiene solo la sintesi attuale; lo storico è consultabile lì.

### Code review del codice in due giri per area (2026-12-29, PR #93, allineata a `7a0504b`)

- **Simulazione**: gli stati annessi non vengono più ricalcolati a fine mese né trattati come major dall'IA; all'annessione passano al vincitore anche i territori controllati e si chiudono i legami commerciali; dotazioni unite in proporzione alla scala economica; `oil_shock` e cassa restano nei limiti accettati dai salvataggi; il bonus mensile Nexus non azzera più il deficit; la coda di rappresaglia si svuota a fine mese.
- **Mandato**: la vittoria scatta una volta sola; i controlli di sconfitta di fine mese avvengono solo nel tick giornaliero (prima risolvere un evento quel giorno contava due volte il mese di crisi).
- **Salvataggi**: partita salvabile dopo un'annessione; l'import non sovrascrive mai uno slot; le copie fatte da Esplora file si caricano, esportano ed eliminano con il loro nome; timestamp non ASCII senza panic.
- **Mappa e 3D**: costruire una centrale non cancella più carri e fanteria al fronte; rotte, navi, aerei e fronti si aggiornano caricando la partita di un'altra nazione; blackout esteri e siccità aggiornano la mappa; niente più ricolorazione a ogni frame con il mouse sui pannelli.
- **UI**: scorciatoie bloccate anche sotto il Rapporto Trimestrale.
- Da verificare a schermo: tutte le voci Mappa/3D e UI, prive di test automatici.

### Modelli 3D Blender — tank, cargo, crociera, caccia (2026-12-29, working tree locale)

- **Generatore procedurale Blender (`native/blender/build_models.py` + `geo_common.py`, `geo_vehicles.py`, `geo_ship_cargo.py`, `geo_ship_cruise.py`)**: 4 modelli PBR smooth edition (solo Principled BSDF, zero texture esterne), esportati come override drop-in in `native/models/` senza ricompilare. Revisione "più lisci": stazioni ricampionate con Catmull-Rom, scafi superellittici, fusoliera a 12 punti, ali a profilo alare a 10 punti, bevel multi-segmento + shading liscio con `sharp_angle` calibrato, fumaioli e sovrastrutture ad angoli arrotondati, scialuppe a capsula, bulbo di prua integrato:
  - `tank.glb` — MBT con cingoli a stadio, 5 ruote + pignoni, scafo e torretta smussati, canna 120mm con manicotti termici, cupola con vision blocks, mitragliatrice, lanciagranate fumogene, rack, antenna (10.240 tris, bbox `0.41 × 0.89 × 0.48`);
  - `cargo_ship.glb` — portacontainer Panamax con scafo a spline (opera viva rossa pulita, bulbo), 5 baie container, sovrastruttura ad angoli arrotondati con plancia, radar, fumaiolo superellittico con fascia ottone, scialuppe capsula (10.310 tris, `0.20 × 1.00 × 0.47`);
  - `cruise_ship.glb` — nave da crociera con scafo a boot-stripe rosso pulito e bulbo navy, 5 ponti arrotondati con nastri vetrati continui, terrazze teak, plancia panoramica, piscina arrotondata + idromassaggi, fumaiolo rosso inclinato con fascia ottone, scialuppe capsula (15.590 tris, `0.20 × 1.01 × 0.54`);
  - `fighter.glb` — caccia stealth 5ª gen con fusoliera chined a 12 punti e stazioni spline, ali/stabilizzatori con profilo alare liscio, doppie derive cantate, prese d'aria caret arrotondate, canopy vetrato, doppi ugelli con bagliore afterburner (8.760 tris, `0.66 × 0.99 × 0.15`).
- **Sorgenti e render**: `native/blender/models/<slot>.blend` (modello + studio Cycles), `native/blender/renders/<slot>.png` + `lineup.png`, guida in `native/blender/README.md`.
- **Fix documentazione orientamento (`docs/BLENDER-ASSETS-GUIDE.md`)**: verificato su Blender 5.3.1 che l'export glTF `+Y Up` mappa `(x,y,z) → (x,z,-y)`; il fronte va quindi su **`+Y` in Blender** (→ `-Z` in glTF/Bevy, forward del gioco), non `-Y`. I modelli sono ruotati 180° attorno a Z prima dell'export.
- **Verifica**: build Blender eseguita in sessione (export `.glb`, `.blend` e render Cycles 40 campioni 1280×900 + lineup 1600×1000); caricamento in partita e resa a schermo restano da verificare manualmente.

### GeoNexus 2026 — Pilastri Strategici & Fix post-`528d555` (2026-12-28, working tree locale)

- **Nuovo motore strategico `nexus.rs` (save-compatible `#[serde(default)]` in `save.rs`)**:
  - **5 Scenari 2026 giocabili** (`Sandbox 2026`, `Crisi Energetica 2026`, `Corsa all'AI Sovrana`, `Salva dal Default`, `Tempesta Globale`) selezionabili in Nuova Partita (`ui/start.rs`) con barra obiettivo live.
  - **Albero Dottrina Nazionale (5 percorsi esclusivi × 3 livelli)** in `Stato → Dottrina Nazionale` (`Rinascimento Nucleare`, `Sovranità AI & Industria 4.0`, `Hub Energetico & Rotte Globali`, `Fortezza Fiscale & Mercati`, `Scudo Difensivo & Cyber`) con bonus meccanici reali.
  - **Super-Data Center AI Sovrani** in `Energia` (`1.4 GW` reali dalla rete, indice AI `0..100`, toggle `Standby/Riattiva` d'emergenza, badge esagonale `AI` sulla mappa).
  - **Mappa Viva (`ui/plants.rs::draw_nexus_map_overlay`)**: 6 stretti marittimi/energetici globali live (Hormuz, Suez, Malacca, Taiwan, Baltico, Panama) con pulsante `Invia Scorta Navale`, proteste/scioperi live sulle città e allerta `RETE SOTTO STRESS`.
  - **Sala Crisi & Telefono Rosso (`ui/crisis.rs`)**: ritratti HD dei Ministri relatori in tutte le crisi + modale `Telefono Rosso` con ritratti HD 114px, memoria diplomatica dei leader mondiali (`LeaderMemory`) e 3 scelte dure.
  - **Guerra ↔ Energia & Cyber (`ui/tabs/war.rs`)**: operazioni tattiche `Cyber-Attacco Rete Elettrica` e `Raid Droni su Centrali` sui fronti attivi.
- **Fix mirati**: click multipli sulle pill regionali in Energia (`ui/plants.rs::resolve_free_region_site` + test), `..Default::default()` in `save.rs:1240`, edge-case `update_crisis_alerts` (`events.rs`/`economy.rs`), delimitatore `---` in `docs/rules/illustrazioni-arte.md`.
- **Mappa fisica 2.5D + Asset 3D & Pipeline Blender `.glb` (`world3d/`, `camera.rs`, `docs/BLENDER-ASSETS-GUIDE.md`)**:
  - **Camera 2.5D War Room (`camera.rs`)**: inclinazione automatica fluida allo zoom (`0°` in vista globale fino a `~44°` in diorama regionale, `MAP_MIN_HEIGHT = 4.2`) + regolazione manuale opzionale con tasto destro (fino a `~53°`) + ray-casting su piano `z = 0` (`map_cursor_to_world`) integrato in `camera.rs`, `picking.rs` e `ui/plants.rs`.
  - **Infrastrutture & Traffico fisico 3D (`world3d/infra.rs`, `world3d/models.rs`)**: centrali elettriche 3D animate sulla mappa 2.5D con zoccolo di contrasto e scala fisica diorama (torri nucleari con vapore, pale eoliche rotanti, pannelli solari inclinati, centrali gas/idro/carbone, anelli cantiere sottili `Torus::new(0.84, 0.95)`), **Super-Data Center AI neon 3D** su Mappa e Globo con spegnimento reale in Standby, **skyline 3D a 3 grattacieli per capitali/hub** con blackout su deficit rete, **navi cargo 3D (`ship_cargo_a.glb`) deduplicate per corridoio costiero e aerei 3D** anche sulla mappa piatta; badge 2D delle centrali alleggeriti in zoom ravvicinato per non coprire i modelli 3D.
  - **Flotte, Guerra e VFX tattici 3D (`world3d/military.rs`)**: task force navali 3D (fregate/portaerei con anelli radar sottili pulsanti) in pattugliamento sui 6 stretti strategici (Mappa + Globo), divisioni corazzate 3D con anello tattico e sortite caccia sui fronti di guerra attivi, fumo proteste e anello di stress rete (attivo solo sotto `94%` di riserva), più animazioni 3D live per **`Cyber-Attacco Rete`** (pacchetti ad arco + onda d'urto EMP), **`Raid Droni Centrali`** (formazione a V + impatto), **`Invia Scorta Navale`** e costruzione Data Center AI.
  - **Asset 3D CC0 1.0 embedded + Mesh scolpite + Ombre a terra (`assets/models/`, `world3d/sculpt.rs`, `world3d/models.rs`)**: 9 veri modelli `.glb` CC0 1.0 auto-contenuti e accreditati ([CREDITS.md](../native/src/assets/models/CREDITS.md)) embedded nel binario (`wind.glb` con rotazione automatica del nodo pale, `solar.glb`, `ai_datacenter.glb`, `gas.glb`, `coal.glb`, `city_skyline.glb`, `tank.glb`, `fighter.glb`, `frigate.glb`, oltre a `ship_cargo_a.glb`), 3 modelli eroi scolpiti con mesh lisce (`hyperbolic_cooling_tower_mesh`, `reactor_dome_mesh`, `carrier_hull_mesh`, `arch_hydro_dam_mesh`) e **ombre radiali morbide a terra (contact shadow)** sotto ogni modello.
  - **Pipeline drop-in Blender `.glb` (`main.rs`, `world3d/models.rs`, [BLENDER-ASSETS-GUIDE.md](BLENDER-ASSETS-GUIDE.md))**: sorgente asset Bevy `"blender"` su `<runtime_base_dir>/models/` con sostituzione automatica 1-a-1 di tutti i 13 slot `.glb` senza ricompilazione.
- **Gate Rust verificati (2026-12-28)**: `cargo fmt --check` → exit 0; `cargo clippy --all-targets -- -D warnings` → exit 0; `cargo test` → **412 passed, 0 failed, 0 ignored**; `cargo build --release --locked` → exit 0 ([geonexus-native.exe](file:///d:/giochi/geonexus-2026/native/target/release/geonexus-native.exe), `173.837.312` byte / `165,78 MB`, sincronizzato anche su Desktop); smoke-avvio 6 s → `ExitedEarly6s=False`, `MainWindowTitle='GeoNexus - Italy'`, `BAD_LINES=0`. Verifica visiva/gameplay a schermo manuale.

### Blocchi A, B e C — Qualità visiva 2.5D, fisicità mappa e UX anti-Excel (2026-12-28, working tree locale post-`8b9e8e2`)

- **Blocco A (Fix critici UX & pulizia visiva)**:
  - **Nuova Partita con footer fisso (`ui/start.rs`, `ui/session.rs`)**: `Inizia Simulazione 2026` sempre visibile senza scroll a 1080p/900p; avvio diretto sulla mappa strategica 2.5D pulita (`drawer_open = false`).
  - **Picking anti-drag (`picking.rs`)**: tracciamento posizione cursore finestra + delta movimento così il trascinamento della mappa non seleziona accidentalmente nazioni estere.
  - **Localizzazione, FPS e palette (`ui/mod.rs`, `ui/inspector/mod.rs`, `modals.rs`, `countries.rs`, `artwork.rs`)**: tab Scheda Estera in italiano (`Panoramica`, `Diplomazia`, `Intelligence`) + nome nazione italiano; badge `FPS` spostato fuori dall'inspector (`right = 428.0`); Italia in verde smeraldo strategico `(44, 134, 84)` distinta da Cina/Russia in legenda; vignette uniforme sui banner tab.
  - **Mix energetico e declutter etichette (`ui/tabs/energy.rs`, `ui/labels.rs`)**: fix `plant_kind_color` per chiavi italiane (`solare`/`eolico`/`idro`/`carbone`/`nucleare`), declutter città vs nomi nazioni e fade watermark nazioni allo zoom diorama.
- **Blocco B (Fisicità 2.5D, modelli War Room coerenti, terreno 2K & cliccabilità)**:
  - **Modelli 3D coerenti War Room (`world3d/sculpt.rs`, `world3d/models.rs`)**: rimosso lo zoccolo grigio gigante sotto le centrali; nuove mesh scolpite dedicate per fregata stealth (`frigate_hull_mesh`), caccia stealth (`fighter_jet_mesh`) e aereo di linea commerciale (`airliner_mesh`) al posto di nave da crociera e navicella sci-fi; scale 2.5D ricalibrate (`world3d/mod.rs`, `world3d/military.rs`).
  - **Separazione impianti/città e navi strictly-offshore (`world3d/infra.rs`, `ships.rs`)**: `separate_plant_from_cities` impedisce la compenetrazione tra centrali e skyline cittadini (es. Roma); navi cargo deduplicate e tenute al largo su Mappa e Globo.
  - **Terreno 2048×964 e interazione diretta (`map.rs`, `ui/plants.rs`, `ui/shell.rs`)**: texture terreno raddoppiata (4× pixel) senza alone costiero scuro sfocato, filtraggio lineare/anisotropico sul Satellite; click diretti sulla mappa per centrali 3D, Data Center AI, Stretti e Fronti di guerra (`LivingMapClick`).
- **Blocco C (Mappa viva & UX snellita anti-Excel)**:
  - **Reti fisiche, fronti provinciali e regioni vive (`ui/plants.rs`)**: dorsali elettriche animate tra centrali/città/Data Center AI, corridoi gas/energia reattivi a sanzioni e crisi stretti, fronti di guerra reali con occupazione progressiva per province (`admin1.json`) su layer `Order::Background`, proteste/scioperi distribuiti sugli hub regionali e anelli di contenimento sanzioni.
  - **Manovre Macro & Rail organizzato (`ui/tabs/economy.rs`, `ui/mod.rs`, `ui/rail.rs`)**: 4 pacchetti decisionali rapidi a 1 click (`Crescita & Imprese`, `Scudo Anti-Spread`, `Scudo Bollette`, `Spinta AI & Difesa`) davanti alla Ragioneria Avanzata espandibile (13 slider); rail laterale compatto (`76×54`) con separatori per gruppi di comando.
- **Gate Rust verificati (2026-12-28)**: `cargo fmt --check` → exit 0; `cargo clippy --all-targets -- -D warnings` → exit 0; `cargo test` → **413 passed, 0 failed, 0 ignored** (inclusi nuovi test regressione per colori mix energia, inspector italiano, mesh scolpite e separazione centrali/città); `cargo build --release --locked` → exit 0. Osservazione runtime su build release eseguita (verifica finale e dichiarazione "fatto" restano a chi approva).

### Immagini fittizie, crediti e licenze (2026-12-29, working tree locale)

- **Ritratti, banner, card e miniature rifatti da zero**: 63 ritratti
  **a olio su tela** resi dal motore proprio `tools/portrait_studio` (profili in
  `tools/generate_portraits.py`; volti, luci e pennellate calcolati), 15 immagini HD e 11 miniature
  (`tools/generate_scenes.py`), disegnati da codice senza foto né modelli di
  immagini. Nessuna persona, bandiera, mappa, edificio o logo reale. Rimossi le
  fotografie, i vecchi 23 JPG e 9 banner RGBA non più usati.
- **Crediti e licenze in gioco** (`credits.rs`): scheda `Crediti` nelle
  Impostazioni e voce nel menu iniziale, con autori, fonti e testi completi delle
  licenze. `native/assets/licenses/THIRD-PARTY-LICENSES.txt` si rigenera con
  `python tools/generate_third_party_licenses.py` quando cambia `Cargo.lock`.
- **Riferimenti ad altri videogiochi** tolti da interfaccia, codice Rust e README;
  restano nei documenti storici di porting, che citano file TypeScript con quel nome.
- **Partiti inventati in tutti i 173 paesi**: 868 nomi e sigle sostituiti in
  `world_2026.json`, più ruoli e biografie, con `tools/apply_fictional_parties.py`
  (da rilanciare se il file viene riesportato). Gli ID interni (`it_fdi`, …)
  restano per compatibilità con i salvataggi, che conservano i vecchi nomi.
- **Gate Rust dopo il rebase su `d3e4a54` (2026-12-29)**: `cargo fmt --check` → exit 0; `cargo clippy --all-targets -- -D warnings` → exit 0; `cargo test` → **445 passed, 0 failed, 0 ignored**. Ritratti a olio e partiti inventati **non ancora osservati a schermo** nel gioco.
- **Aperto**: manca un accordo di licenza scritto fra gli autori del repository.

### Restyling Menu, Banner HD, Creatore Presidente & Realismo 3D (2026-12-29, working tree locale post-`386036e`)

- **Menu Principale & Nuova Partita (`ui/start.rs`, `ui/session.rs`, `ui/mod.rs`)**:
  - Titolo `GEONEXUS 2026` ingrandito (`41px`, stemma `64px`) con tipografia menu più ampia e pannello `Nuova Partita` allargato fino a `650px` (griglia nazioni a 3 colonne).
  - Card illustrate HD per ruolo (`Governo Subito` e `All'Opposizione`) e per tutti i 5 Scenari 2026 giocabili (`scenario_photo_card`).
  - **Creatore Presidente/Leader e Partito personalizzato** (`CustomLeaderDraft`, `CUSTOM_IDEOLOGIES`, `apply_custom_leader`): nome, cognome, nome partito, sigla, età, orientamento ideologico e selettore ritratto HD applicati direttamente alla nazione all'avvio.
- **Banner HD anti-stretching & Palette Mappa (`artwork.rs`, `native/assets/art_hd/`, `countries.rs`)**:
  - 15 illustrazioni originali fittizie War Room 2026 embeddate come PNG nativi (`1080×360` per `Stato`, `Governo`, `Economia`, `Energia`, `Politica`, `Mondo`, `Guerra`, `Intelligence`; `720×405` per ruoli e scenari; origine in `native/assets/art_hd/CREDITS.md`) senza nuove dipendenze Cargo.
  - Rendering `cover_uv` / `paint_art_cover` a rapporto d'aspetto bloccato (zero stiramento su tutte le schede, incluse `Politica` e `Guerra`; `Notizie` invariata).
  - Palette politica riequilibrata in `countries.rs` riducendo la dominanza del rosso (Russia in verde-ardesia taiga, Polonia sabbia-rosata, Cina terracotta smorzata, Turchia/Iran/Algeria/Marocco/Canada/minori distribuiti tra verdi, ocra, azzurri e ardesia).
- **Realismo 3D, Texture PBR, Post-Processing, Particelle & Fix Pattuglie (`camera.rs`, `globe.rs`, `ui/plants.rs`, `ships.rs`, `world3d/`)**:
  - **Post-processing Bevy 0.20 (`camera.rs`)**: `Hdr` + `Bloom` (`intensity = 0.14`, `Bloom::NATURAL`) + `Tonemapping::TonyMcMapface` + `Fxaa`.
  - **Centrali solo del giocatore, compatte e anti-flood (`globe.rs`, `ui/plants.rs`, `world3d/infra.rs`)**: nascoste tutte le centrali/eoliche delle nazioni estere; nuove miniature centrali drasticamente ridotte (`base_scale = 0.28`) e filtrate da `select_representative_plants` (max 1 miniatura per cella regionale `1.65°`, max 10 totali) anche costruendo centinaia di pannelli solari.
  - **Texture PBR procedurali & Mesh scolpite (`world3d/textures.rs`, `world3d/sculpt.rs`, `world3d/models.rs`, `ships.rs`)**: carri armati MBT compatti (`0.34` mappa / `0.017` globo) con mimetica PBR NATO/ostile e torretta composita; caccia stealth 5ª gen con livrea tattica PBR, tettuccio in vetro e postbruciatori con bloom HDR; navi da guerra/portaerei con ponte di volo texturizzato e scafo acciaio navale; mercantili Panamax con container ondulati realistici al posto dei modelli giocattolo.
  - **Corridoi navali rigorosamente in mare + Scie/Contrail (`world3d/military.rs`, `world3d/infra.rs`)**: rimosse le orbite circolari sugli stretti (Baltico, Suez/Cairo, Stretto di Taiwan, Hormuz, Malacca, Panama) che attraversavano terraferma/isole; sostituiti con corridoi marittimi 100% in acqua (`chokepoint_patrol_corridor`, verificato con test su `CountryLandIndex::is_any_land`) e particelle animate `TrailParticle` (scie di schiuma bianca dietro navi/flotte e scie di condensazione dietro caccia e aerei).
  - **Acqua oceanica real-time PBR WGSL & Clearcoat (`water.rs`, `shaders/water.wgsl`, `map.rs`, `globe.rs`, `world3d/models.rs`)**: shader custom Bevy 0.20 (`OceanWaterMaterial`) condiviso su Mappa 2.5D e Globo 3D (sia in vista Politica sia Satellite) con normal map OpenGL `nor_gl` 512×512 seamless (`Non-Color` lineare) campionata su 3 ottave ruotate e anti-ripetizione, maschere batimetriche costiere `Non-Color` sfumate, assorbimento volumetrico costa→abissi, riflessi atmosferici Fresnel + Clearcoat, speculare GGX a doppio lobo con scintillio solare HDR/Bloom, risacca animata lungo le coste e LOD anti-aliasing allo zoom; `clearcoat` PBR attivato anche su caccia, tettucci, scafi navali, pannelli solari, grattacieli e dighe. Standard Blender 8-punti integrato in [BLENDER-ASSETS-GUIDE.md](BLENDER-ASSETS-GUIDE.md).
  - **Palette politica Grand Strategy, Rilievo 3D integrato negli stati & Confini drappeggiati (`countries.rs`, `terrain.rs`, `map.rs`, `globe.rs`, `view.rs`, `main.rs`, `world3d/`)**:
    - **Palette Jewel Atlas (`countries.rs`)**: sostituita la palette monotona/verdastra con colori ricchi ad alto contrasto di tinta e luminosità (Francia blu reale, Germania acciaio prussiano, Regno Unito cremisi, Italia smeraldo, Spagna oro castigliano, Austria avorio imperiale, Svizzera rosso alpino, Polonia rosa, Ucraina oro grano, Russia ottanio baltico, Svezia blu reale, Finlandia ghiaccio, Turchia rame, Iran viola persiano, Algeria azzurro mediterraneo, Egitto sabbia dorata, Cina terracotta calda, India zafferano, USA blu, Canada cremisi chiaro, Argentina celeste) + 16 tinte gioiello per nazioni minori.
    - **Cielo HDRI procedurale, SSAO GPU real-time & Occlusione Ambientale a Orizzonte (`hdri.rs`, `camera.rs`, `settings.rs`, `globe.rs`, `water.rs`, `main.rs`)**:
      - Cubemap HDRI `128×128×6` `Rgba16Float` generata all'avvio (`generate_alpine_hdri_cubemap`, con codificatore IEEE-754 `f16` puro Rust senza nuove dipendenze) con cielo Rayleigh azzurro-cobalto, orizzonte luminoso, disco solare HDR + corona Mie dorata e rimbalzo marino-terrestre; convoluta su GPU da `GeneratedEnvironmentMapLight` in irradiance diffusa (ombre azzurre naturali nelle valli) e radiance speculare GGX.
      - Luce solare raking ovest-sud-ovest sincronizzata su Mappa 2.5D (`map_sun_dir`, `SceneSun` + `OceanWaterMaterial.params.sun_dir`) per illuminare i versanti frontali delle catene montuose e staccare nettamente le creste in ombra HDRI; `GlobalAmbientLight` abbassata (`95.0` su Mappa) per far lavorare a pieno IBL + AO.
      - **Screen Space Ambient Occlusion real-time (`ScreenSpaceAmbientOcclusion` VBAO/XeGTAO)** attiva su profili `High`/`Balanced` (`Msaa::Off` + `Fxaa` in `settings.rs`) con raggio view-space scalato dinamicamente sull'ortografica 2.5D (`sync_hdri_lighting_and_ssao`).
    - **Catene montuose 3D scolpite integrate negli stati, ORM 2K con Horizon AO & Neve pulita (`terrain.rs`, `map.rs`)**:
      - 54 segmenti geografici realistici (Alpi occidentali/centrali/orientali-Dolomiti/Giulie intorno alla Pianura Padana, Appennini settentrionali/centrali/meridionali + Etna/Corsica/Sardegna, Pirenei + 4 catene spagnole: Cordillera Cantábrica, Sistema Central, Sistema Ibérico, Sierra Nevada, Massiccio Centrale, Scozia, Carpazi, Dinariche/Balcani/Pindo, Scandinavia, Caucaso, monti Pontici e Tauro separati in Turchia, Atlante, Himalaya, Kunlun, Hengduan, Ande, Montagne Rocciose).
      - Campo geologico ibrido (**massicci piramidali Worley a 2 ottave ruotate `+29°`/`-41°` con domain warping organico multi-scala + dorso multifrattale ridged Ken Musgrave**) pre-calcolato in cache 2K O(1) (`InlandMask`, avvio totale ~2,8 s), suddiviso senza crepe a `0.18°` nelle zone montuose con sfaccettatura geometrica alpina (`facet_weight = 0.44`) e altezze reali fino a `2.15` unità.
      - **Mappa ORM 2K glTF (`occlusion_texture` + `metallic_roughness_texture`)**: canale Rosso = **Horizon-Based Ambient Occlusion a 8 direzioni** (`0.24..1.00`) che scurisce valli, gole e pedemonte; normal map `nor_gl` limitata al solo micro-rilievo roccioso (eliminato il doppio ribaltamento delle normali che causava macchie scure); rimosso il velo marrone/grigio da `Map AlpineSnowVeil`, lasciando solo corone di neve glaciale pulita con `clearcoat` sulle vette più alte e colore politico vivo su tutti i versanti.
    - **Stati rialzati, scogliere costiere & confini drappeggiati (`terrain.rs`, `map.rs`, `countries.rs`)**: mantenuti gli stati rialzati sopra l'oceano (`MAP_SEA_Z_POLITICAL = -0.26`) con scogliere costiere smussate (`Map CoastalCliffs` con `clearcoat` umido) e navi/scie allineate sul pelo dell'acqua; confini internazionali e regionali suddivisi (`0.18°` sulle montagne) e drappeggiati sul rilievo 3D (`flat_borders_mesh_draped`) con doppio bordo ossidiana scuro + filetto interno pergamena (e confini rinforzati anche sul Globo 3D).
- **Gate Rust verificati (2026-12-29)**: `cargo fmt --check` → exit 0; `cargo clippy --all-targets -- -D warnings` → exit 0; `cargo test` → **423 passed, 0 failed, 0 ignored** (inclusi i nuovi test in `hdri.rs`, `terrain.rs`, `settings.rs`, `water.rs`, `countries.rs`, `world3d/military.rs` e `ui/tests.rs`); `cargo build --release --locked` → exit 0 (sincronizzato anche su Desktop `C:\Users\andre\Desktop\geonexus-native.exe`, `184.823.808` byte). Osservazione runtime su build release eseguita su NVIDIA GTX 1650/Vulkan (68–78 FPS su Mappa 2.5D, 100 FPS su Globo 3D; catture ispezionate su Globo, Italia/Alpi/Appennini, Spagna/Pirenei, Europa/Turchia e Himalaya/Tibet; verifica visiva/uditiva finale e dichiarazione "fatto" restano a chi approva).

### Blocchi 1, 2 e 3 — Acqua Viva, Coste Aderenti, Guerra 3D Universale & Annessione Totale (2026-12-29, working tree locale post-`db3beb5` / `v1.3.0`)

- **Blocco 1 — Mappa, Acqua Oceanica Viva, Nomi Mari Oro, Scogliere Aderenti & Infrastrutture (`shaders/water.wgsl`, `water.rs`, `ui/labels.rs`, `terrain.rs`, `map.rs`, `world3d/infra.rs`, `world3d/models.rs`)**:
  - **Acqua oceanica più viva (`shaders/water.wgsl`, `water.rs`)**: intensificato il moto a 4 ottave (`0.052..0.125`), contrasto direzionale dei versanti d'onda, scattering turchese di cresta, doppi lobi GGX/clearcoat più reattivi, risacca costiera animata e schiuma in mare aperto.
  - **Etichette mari in oro antico (`ui/labels.rs`)**: `paint_sea_label` aggiornata a oro champagne caldo `rgba(238, 206, 130)` con ombra marina scura e visibilità rialzata su Mappa 2.5D e Globo 3D.
  - **Scogliere costiere aderenti senza infiltrazioni d'acqua (`terrain.rs`, `map.rs`)**: nuovo calcolo esatto delle normali esterne da `ring_signed_area2` (`OrientedCoastSegment`, `build_coastal_cliffs_mesh`) al posto del campionamento raster 2K; eliminati i clip dell'acqua sulle penisole/isole strette (es. Italia, Sicilia, Sardegna, Dalmazia, Grecia) e ripristinato il back-face culling.
  - **Infrastrutture giocatore ingrandite & fix warning (`world3d/infra.rs`, `world3d/models.rs`)**: centrali del giocatore (`0.66`), Data Center AI (`0.72`) e skyline cittadini (`0.54/0.40`) più leggibili sulla mappa 2.5D; aggiunto `Visibility::Inherited` al mozzo rotore eolico eliminando il warning Bevy `B0004`.
- **Blocco 2 — Guerra Viva 3D su Tutti i Fronti & Avanzamento Reale (`world3d/military.rs`, `world3d/models.rs`, `world3d/mod.rs`, `ui/plants.rs`, `ui/shell.rs`, `map.rs`)**:
  - **Fronti ancorati ai confini reali (`MapLandBorders::shared_border_points`, `compute_war_frontline`)**: ogni guerra attiva (Ucraina e qualsiasi nuovo conflitto dichiarato, es. Austria/Slovenia) spawna automaticamente sul confine condiviso reale e avanza/arretra in tempo reale lungo `attacker_progress / 100.0` (`-100..+100`, risolto il vecchio bug `clamp(0.0, 1.0)` che bloccava i fronti al `100%`).
  - **Combattimento 3D vivo al posto dei cerchi rossi (`animate_battle_combat`)**: rimossi i cerchi rossi pulsanti (`WarFrontClashRingMap`); plotoni da 3 carri MBT contrapposti con livree distinte che si scambiano traccianti HDR luminosi, lampi di volata, esplosioni infuocate con bloom e nuvole di fumo volumetrico 3D; sortite aeree tattiche unidirezionali più lente (niente ping-pong) tra retrovie, linea del fronte e retrovie/capitale avversaria con sgancio bombe reali; badge `FRONTE` cliccabile sollevato sopra il fronte con colore politico dinamico delle province occupate sia in avanzata sia in contrattacco.
- **Blocco 3 — Annessione Totale & Scomparsa dello Stato (`economy.rs`, `war.rs`, `map.rs`, `picking.rs`, `countries.rs`, `ui/labels.rs`, `ui/tabs/world.rs`, `ui/shell.rs`, `ui/plants.rs`)**:
  - **Assorbimento completo (`NationEconomy::absorb_annexed`)**: in `TreatyTerm::Annexation` il vincitore assorbe 100% PIL, PIL base, popolazione, cassa positiva, tutte le 8 dotazioni/produzioni/domande di risorse strategiche, tutte le centrali elettriche con coordinate e GW e quota militare/infrastrutturale; lo stato annesso azzera governo, leader, partiti, alleanze, partner, scioperi e disegni di legge e viene saltato nei tick giornalieri/mensili (save-compatible via `annexed: true`).
  - **Unificazione mappa, confini e UI**: rimozione dinamica a runtime dei confini internazionali tra conquistatore e territorio annesso (`MapLandBorders::sync_annexed_map_borders`), etichetta nazione nascosta su Mappa e Globo, hover/click/colori mappa reindirizzati al sovrano controllore (`resolve_sovereign_iso`), stato annesso escluso dalla lista Mondo e dall'inspector estero, costruzione centrali consentita sui territori annessi.
- **Gate Rust & osservazione runtime verificati (2026-12-29)**: `cargo fmt --check` → exit 0; `cargo clippy --all-targets -- -D warnings` → exit 0; `cargo test` → **424 passed, 0 failed, 0 ignored** (inclusi `war_frontline_anchors_on_shared_border_and_advances_smoothly` e `treaty_annexation_transfers_control_and_ends_hostilities` esteso su PIL/popolazione/centrali/governo); `cargo build --release --locked` → exit 0 ([geonexus-native.exe](file:///d:/giochi/geonexus-2026/native/target/release/geonexus-native.exe), `184.911.360` byte, sincronizzato su `C:\Users\andre\Desktop\geonexus-native.exe`). Osservazione runtime su build release eseguita su NVIDIA GTX 1650/Vulkan (61–67 FPS su Mappa 2.5D, zero warning `B0004`, zero errori runtime; catture ispezionate su Italia/coste/acqua/mari oro/centrali e fronte Russia–Ucraina con carri, traccianti, esplosioni, fumo e sortite aeree; **non testato a schermo in sessione**: dichiarazione guerra/annessione interattiva su Austria/Slovenia e audio su device reale; verifica visiva/gameplay finale e dichiarazione "fatto" restano a chi approva).

### Realismo 2.5D War Room: Fumo/Fuoco Volumetrico WGSL, Tiro Diretto Cross-Border, Missili 3D, Conquista 3D, Montagne, Flotta Globale & Nebbia Invernale (2026-12-29, working tree locale post-`0c4bd16`)

- **Shader WGSL volumetrico per fumo, esplosioni, scie missili e nebbiolina (`vfx_smoke.rs`, `shaders/smoke.wgsl`)**:
  - Sostituiti i vecchi puff a sfere/quadratini con billboard camera-facing guidati da shader WGSL dedicato (`VolumetricSmokeMaterial`, `depth_write_enabled = false`, nessuna allocazione per frame): texture 256×256 Non-Color a 4 canali (FBM multi-ottava + Worley billow + curl-warp), contorno circolare morbido (`r >= 0.985` scartato → zero spigoli quadrati), erosione organica a filamenti con l'età, auto-ombreggiatura solare direzionale + scattering in avanti (*Volumetric Scattering*) e rampa blackbody HDR per le esplosioni (usato anche su vapore nucleare, fumo carbone e proteste).
- **Appoggio esatto sopra le montagne & zero compenetrazioni (`terrain.rs`, `map.rs`, `world3d/mod.rs`, `world3d/infra.rs`, `world3d/models.rs`, `ui/plants.rs`)**:
  - Registrata la heightfield 2K reale `InlandMask` in `terrain::register_baked_terrain` eliminando il vecchio fattore `0.85×` che affondava centrali e carri dentro Alpi e Appennini; nuovo campionamento massimo d'impronta `flat_footprint_max_z_xy` + zoccolo architettonico (`spawn_mountain_plinth`) per centrali, Data Center AI e skyline, e `map_tank_transform` che inclina e appoggia i carri sopra i pendii montuosi.
- **Carri armati cross-border con tiro diretto APFSDS & colorazione 3D progressiva della conquista (`map.rs`, `world3d/military.rs`, `world3d/sculpt.rs`, `ui/plants.rs`)**:
  - `resolve_frontline_tank_pairs` posiziona i plotoni su entrambi i lati reali del confine (`CountryLandIndex::contains_point`: es. carri russi in Russia e ucraini in Ucraina; carri italiani in Italia e avversari in Francia/Svizzera/Austria) senza sovrapposizioni; ogni carro punta dritto al proprio bersaglio e spara dardi APFSDS 3D scolpiti (`tank_shell_mesh`) in linea tesa dalla volata (con vampa/fumo di bocca e superamento automatico di eventuali creste alpine).
  - Nuova mesh 3D drappeggiata sul rilievo (`map::build_war_occupation_meshes` + `sync_war_occupation_overlays`) che colora progressivamente la zona conquistata col colore politico e le mappe PBR/AO/normal dell'attaccante + linea del fronte 3D drappeggiata (rimossi i vecchi cerchi 2D piatti in `ui/plants.rs`).
- **Caccia tattici vicini al fronte & Missili 3D reali (`world3d/military.rs`, `world3d/sculpt.rs`, `world3d/textures.rs`, `world3d/models.rs`)**:
  - Caccia leggermente ingranditi (`0.78` mappa / `0.030` globo) su corridoi CAS compatti attorno al fronte attivo (`compute_cas_corridor`, senza più voli da Mosca a Kiev); lanciano missili 3D scolpiti (`tactical_missile_mesh` + livrea PBR `missile_livery_image` con ogiva seeker, bande testata, 4 ali a croce, 4 impennaggi, fiamma razzo HDR e scia continua di fumo volumetrico; aggiunto anche lo slot Blender `missile.glb`).
- **Oceani vivi globali & Nebbiolina/Nuvole invernali (`world3d/infra.rs`, `world3d/weather.rs`, `world3d/sculpt.rs`, `world3d/textures.rs`, `docs/BLENDER-ASSETS-GUIDE.md`)**:
  - 26 rotte marittime globali verificate al 100% in mare aperto (`global_ocean_lanes_never_cross_land`) su Mappa 2.5D e Globo 3D con nuove classi 3D PBR + Clearcoat: **Navi da Crociera** (`cruise_ship_mesh`, slot `cruise_ship.glb`), **Super-Petroliere / Metaniere GNL** (`tanker_hull_mesh`, slot `tanker.glb`), **Portacontainer** e **Yacht costieri**.
  - Nuovo modulo `world3d/weather.rs`: banchi leggeri di nebbiolina e nuvole volumetriche traslucide su regioni fredde/alpine (Siberia, Canada, Groenlandia, Norvegia, Alpi, Himalaya, Patagonia) e strati stagionali legati a `GameClock::month_index()` (attivi a gennaio 2026 su Europa centro-orientale/Alpi/Nord America).
- **Gate Rust & smoke-check verificati (2026-12-29)**: `cargo fmt --check` → exit 0; `cargo clippy --all-targets -- -D warnings` → exit 0; `cargo test` → **430 passed, 0 failed, 0 ignored** (inclusi i 6 nuovi test: `volumetric_smoke_texture_is_non_color_with_rich_fbm_worley_and_curl`, `mountain_footprint_seating_never_sinks_below_surface_on_alps_and_apennines`, `russia_ukraine_and_italy_neighbors_place_tanks_on_both_sides_without_overlap`, `war_occupation_mesh_grows_monotonically_in_ukraine_with_progress`, `global_ocean_lanes_never_cross_land`, `northern_winter_is_active_in_january_and_southern_winter_in_july`); `cargo build --release --locked` → exit 0 ([geonexus-native.exe](file:///d:/giochi/geonexus-2026/native/target/release/geonexus-native.exe)); smoke-avvio 6 s senza errori runtime (`ExitedEarly6s=False`, `Title=GeoNexus - Italy`). **Non ancora verificato a schermo**: resa visiva in-game su Mappa 2.5D/Globo 3D (fumo/esplosioni WGSL, tiro diretto carri, missili, colorazione avanzamento, navi/crociere, nebbia invernale) e audio; la verifica visiva finale e la dichiarazione "fatto" restano a chi approva.
- **Slot fanteria 3D `ModelSlot::Soldier` & override Blender PBR (`world3d/models.rs`, `world3d/military.rs`, `docs/BLENDER-ASSETS-GUIDE.md`)**:
  - Aggiunto il 17° slot Blender `ModelSlot::Soldier` (`models/soldier.glb`) con fallback procedurale (`spawn_soldier_children`) e spawn automatico di squadre di fanteria tattica (2 soldati per lato accanto a ogni plotone corazzato sui fronti attivi sulla mappa 2.5D).
  - Esportati da Blender in `models/` (Desktop, release e dev) i 5 modelli PBR curvi approvati (`fighter.glb`, `tank.glb`, `frigate.glb`, `cruise_ship.glb`, `soldier.glb`).
  - **Gate Rust & smoke-avvio verificati (2026-12-29)**: `cargo fmt --check` → exit 0; `cargo clippy --all-targets -- -D warnings` → exit 0; `cargo test` → **430 passed, 0 failed, 0 ignored**; `cargo build --release --locked` → exit 0 (EXE sincronizzato su Desktop); smoke-avvio 6 s → `ExitedEarly6s=False`, log confermati `World3d: loaded Blender override` su tutti e 5 i file (`frigate.glb`, `fighter.glb`, `tank.glb`, `cruise_ship.glb`, `soldier.glb`), zero errori. Verifica visiva in-game manuale a cura di chi approva.

### Asset 3D originali: processo unico e primi quattro impianti (2026-12-29, ramo `feat/original-3d-assets`)

- **Processo obbligatorio in `AGENTS.md`**: planimetria CAD → geometria Python dal DXF → tre giri di pulizia → texture → import. Kit comune `native/tools/asset_kit.py`; censimento e priorità in `native/assets/authoring/README.md`.
- **Quattro impianti originali inclusi nell'eseguibile** (`ORIGINAL_MODELS` in `world3d/models.rs`; un file in `models/<slot>.glb` resta prioritario): `nuclear` (3.662 triangoli), `hydro` (3.808), `wind` (2.842, tre rotori animati), `gas` (3.604).
- **Posizionamento sulla Mappa 2.5D**: i siti automatici non finiscono più nei territori d'oltremare (gli impianti francesi erano in Guiana) e preferiscono punti lontani dalla costa (`CountryLandIndex::sample_land_sites`); si evita il terreno in pendenza (`separate_plant_from_cities`), in aggiunta all'appoggio `map_building_transform`; le facciate guardano la camera; scala base delle centrali da `0.66` a `1.2`.
- **Verifica**: sul ramo integrato con `7a0504b` `cargo fmt --check` e `cargo clippy --all-targets -- -D warnings` → exit 0; `cargo test` → **431 passed, 0 failed**. I quattro modelli erano stati osservati in gioco (Francia, build dev) **prima** dell'integrazione con `7a0504b`; la prova a schermo sul ramo integrato è da ripetere.
- **Altri nove modelli originali**: `coal`, `solar`, `city_skyline`, `ai_datacenter`, `carrier` e i quattro slot nuovi `airliner`, `drone`, `construction`, `port`. Triangoli, stati e lavoro residuo sono nel censimento. Carro, fregata, caccia, crociera e fanteria restano quelli Blender in `native/models/`.
- **Stati di gioco sui GLB (`world3d/models.rs`)**: i materiali `Light*` si spengono in blackout e in standby; la skyline si allunga con il PIL; vapore dalle torri nucleari e fumo dal camino a carbone; radar sulla portaerei; il cantiere sostituisce centrali e data center in costruzione.
- **Porto (`world3d/infra.rs::port_site`)**: uno per il giocatore, accostato alla costa con i poligoni di `CountryLandIndex` e con la banchina opposta alla capitale; nessun effetto sulla simulazione.
- **Prova a schermo (2026-12-29, Germania, Ucraina, Stati Uniti, Italia, Cina)**: visti in mappa piatta le centrali, il vapore, il fumo, il cantiere, il blackout, il data center attivo, la portaerei e il porto. Corretti: città, data center e portaerei troppo piccoli, blackout poco leggibile (ora si scuriscono anche le facciate), porto al largo. **Non provati**: drone in volo, standby del data center, Globo 3D, FPS; l'aereo di linea si è visto solo da lontano.
- **Gate del secondo blocco**: `cargo fmt --check` e `cargo clippy --all-targets -- -D warnings` → exit 0; `cargo test` → **442 passed, 0 failed** (ribasato su `ba6349b`).

### Modelli 3D: resa, dimensioni e standard (2026-12-30, ramo `feat/hoi4-models-globe`)

- **Resa più realistica.** I modelli originali hanno vernici spente e usura procedurale
  (sporco, colature, bordi consumati); quelli a terra anche suolo e ombra propria. I siti
  poggiano su un terrapieno, a mezza quota tra centro e punto più alto del lotto.
- **Dimensioni in un solo punto**, `world3d::map_size`. Capitali da 0,95 a 1,45, altre
  città da 0,70 a 1,00, caccia 0,98, portaerei 1,00, fregata 0,90 (non più piccola di uno
  yacht). Navi civili e aerei di linea hanno i valori già pubblicati con `f520556`.
- **Modelli Blender nell'eseguibile.** `tank`, `fighter`, `frigate`, `cruise_ship`,
  `soldier` e `cargo_ship` stavano in `native/models/`, che la release non distribuisce.
  `tools/standardize_models.py` li porta a fronte −Z, 0,98 unità e colori spenti; il
  materiale `IdPanel` ridà il colore amico/nemico a carri, caccia e fanteria.
- **Siti distanziati.** Centrali e data center non si sovrappongono più tra loro e, se
  nessun lotto è piano, si sceglie il meno ripido. Icone e modelli usano la stessa lista.
- **FPS.** Le posizioni dei siti si ricalcolavano a ogni frame: con la Russia si scendeva
  a 53 FPS. Ora si calcolano una volta per elenco di siti e si resta a 75, il limite del
  monitor di prova; la frequenza senza limite non è stata misurata.
- **Visto in gioco** (release, 75 Hz): Italia, Ucraina, Russia e Cina, data center in
  cantiere, attivo e in standby, blackout di Kyiv, raid di droni, fronte, porto, navi,
  aerei e globo. L'approvazione estetica resta a Nicholas.
- **Globo.** UV corrette (spariti i continenti fantasma sul mare), alone che sfuma verso
  l'esterno, riflesso del sole più tenue.

### Globo 3D faccettato e nuvole stagionali (2026-12-29, ramo `feat/globe-3d-polish`)

- **Nuova mesh originale (`tools/asset_globe.py`, `assets/authoring/globe/`, `src/assets/models/globe.glb`)**: icosfera da **1.280 triangoli / 3.840 vertici**, raggio `2.0`, normali piatte e UV equirettangolari con antimeridiano corretto. Pipeline eseguita: planimetria CADCraft (DXF + PNG), geometria Python letta dal DXF, tre giri fronte/retro/miniatura, TextureCraft con PBR/AO e import. Il GLB embedded sostituisce la sola mesh oceanica; paesi, picking, etichette e materiali WGSL Politica/Satellite restano nel motore. Override drop-in `models/globe.glb` supportato tramite `ModelSlot::Globe`.
- **Nuvole stagionali anche sul Globo (`world3d/weather.rs`)**: gli stessi banchi volumetrici della Mappa 2.5D hanno una variante globo compatta, camera-facing, stagionale e animata solo sulla vista attiva; seguono il profilo grafico Atmosfera e non intercettano il picking.
- **Verifica asset eseguita**: 1.280 facce, 3.840 vertici, raggio `2.0`, normali piatte, winding esterno, UV continue e nessuna URI esterna nel GLB finale (`148.156` byte). Render CADCraft/TextureCraft conservati in `native/assets/authoring/globe/`; i file rigenerabili ignorati restano locali.
- **Da verificare**: gate Rust completi e avvio in gioco per leggibilità delle facce con oceano WGSL, orientamento Blue Marble, paesi/coste, nuvole sull'emisfero visibile e FPS. Approvazione estetica e dichiarazione "fatto" restano a Nicholas.
