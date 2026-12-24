# Roadmap e lavoro aperto — 2026-12-24

Solo fatti tracciati: issue GitHub aperte, verifiche in attesa, residui dichiarati
nel track e nell'audit UI. Le priorità P1/P2/P3 sono quelle messe nelle issue, non
inventate qui.

## In attesa di Nicholas (bloccano la chiusura)

- **Verifica visiva e uditiva** dei Blocchi 1-5 e del restyle UI: pannelli
  Guerra, Governo/gabinetto/missioni, Diplomazia/Parlamento/Economia, shell, salvataggi,
  audio (musica 2 stem + SFX), mappa/globo, HUD/popover/ticker/Overview, Laffer,
  Negoziatore Trattati/Vertici/Storico, modali e shell flottante. Solo Nicholas dichiara
  "fatto".
- **Prova su hardware audio reale** e dei 3 display mode / F11.
- **Apertura del repo in Antigravity** da parte del collega: preferenze
  Settings → Customizations con `AGENTS.md`, 6 skill e 5 regole caricate.

## Issue GitHub aperte (estratto dal repo upstream)

### Rilevanti per il motore nativo

| Issue | Priorità/label | Tema |
|---|---|---|
| #42 | P1 · bug, codice | Bilanciamento fiscale: vera curva di Laffer e reazione a tasse estreme (exploit IRPEF 55%) |
| #30 | P2 · enhancement, ui | Globo 3D: allineamento qualità visiva alla mappa 2D (rilievi, etichette, legenda, marker) |
| #28 | P2 · enhancement, ui | Mappa 2D: legende con campioni colore, viste tematiche, gerarchia etichette province |
| #38 | P3 · enhancement, funzioni | Posta in gioco e ritmo macro: Contratto di Governo, crisi, dipendenza energetica, briefing trimestrale |
| #37 | P3 · enhancement, funzioni | Parlamento dinamico: iter legislativo, franchi tiratori, coalizione, abrogazione |
| #36 | P3 · enhancement, funzioni | Trade-off su Decreti di Gabinetto, Vertici Esteri e rigenerazione Capitale Politico |
| #32 | P3 · enhancement, funzioni | Profondità sistemi: pannello Difesa in pace, manovra economica collegata al Parlamento, stinger audio |
| #22 | enhancement, codice | Nomi in base alla nazione |

### Ombrello e vecchio stack

- #19 (codice), #20 (ui), #18 (funzioni): issue ombrello dei blocchi; parte del
  contenuto è stata coperta dai Blocchi 1-4 nativi, da riconciliare lato GitHub.
- #5, #6, #7, #8, #9, #10, #12, #13: scritte per il vecchio stack TypeScript
  (`simulation.ts`, `diplomacy.ts`, ecc.). Da riadattare al nativo o chiudere come
  obsolete.
- #11 (documentation): "L'architettura non descrive clima, sanzioni, blocchi,
  ricerca e tempesta" — indirizzata dalla riscrittura di questo giro
  (`docs/ARCHITECTURE.md`); da chiudere lato GitHub.
- #14, #15, #16, #17, #23: già chiuse su upstream (memoria di sessione 2026-12-24).

## Blocco 5 — allineamento al web `573eaa5` (working tree)

- Inventario e gap: `docs/track/blocco5-573eaa5-inventario.md` (50 concetti,
  27 gap: 9 P0, 14 P1, 4 P2; stato implementazione in §5).
- Implementato nel working tree sopra `1019d7d` (non committato; gate: 304 test
  verdi): snapshot Day-0/Day-1 sincronizzato (oil shock 5, 5 news live, trattati
  opening raw, history/causal log), breakdown KPI/Laffer e fattori voto,
  `OppositionAction::Obstruction` + news, sync trattati Trade/Energy, `NewsLog`
  strutturato con parse old-save.
- UI: pass A/B/C1/C2 — HUD 5 KPI cliccabili + popover, pausa/pill/selected-paused,
  ticker 5 news full-width, Notizie card+filtri, Overview strip/catena/quick-nav,
  Laffer UI, Parlamento con breakdown/primary reason, azioni opposizione in Aula +
  Campagna con `Apri Aula`, Intelligence/Energia/Mondo paginato, inspector estero,
  Vertici tra Funzionari 6 track, Negoziatore Trattati/Vertici/Storico, Dossier/Nomina
  modali theme, shell flottante (rail/dock/drawer/inspector), icone/token.
- Backend trattati/verti: `TreatyMeta`/`TREATY_ORDER`/`treaty_meta`,
  `get_treaties_between`, `evaluate_treaty_acceptance`, `propose_detailed_treaty`,
  `renew_treaty`, `revoke_treaty`, `ExchangeRecord`/`exchange_log` (cap 50),
  `SummitTrack::ORDER/meta`, `summit_official`, `summit_cooldown_remaining`, test
  `detailed_treaty_tests`.
- Musica: 2 stem procedurali 96 s (32 battute 80 BPM) base + tensione (guerra/crisi)
  con crossfade; SFX invariati; 4 test dedicati.
- Residui: verifica visiva/uditiva di Nicholas; CO2 non esposto → `Prezzo Elettricità`
  in Energia; B01/B07 parziali (colori hardcoded/3 ComboBox); alert rail senza
  Stato/Intelligence; nessun test UI automatico. Non è dichiarato "fatto".

## Audit UI nativo (analisi statica)

`docs/track/ui-audit-2026-12-24.md` elenca difetti e polish con severità e sforzo:
- bug funzionali/UX (es. tab Intelligence vuota con selezione estera, inspector
  sintetico, dossier/nomina fuori standard modale, footer drawer);
- coerenza visiva/tema (colori off-palette, widget egui grezzi, progress bar);
- delta verso il web post-`573eaa5` (HUD cliccabile, ticker, rail, dock) e una
  checklist di 15 interventi ordinati.
Stato risoluzione post pass A/B/C1/C2: in testa al documento (A01-A15, B01-B14);
residui aperti in `TRACK-MIGRAZIONE-NATIVA.md` (Blocco 5). Non è una verifica
runtime: la verifica visiva/uditiva è di Nicholas.

## Residui dichiarati nel track di migrazione

- Concetti marcati `non applicabile` con motivazione (FlagBadge, hatch guerra,
  emissive per-stato, CSS filter ritratti, ecc.) in
  [TRACK-MIGRAZIONE-NATIVA.md](TRACK-MIGRAZIONE-NATIVA.md), incluse le deviazioni
  del Blocco 5 (CO2, `Treaty` senza id/titolo, alert rail, bandiere).
- Verifica runtime dei percorsi non coperti da test automatici (modali, hover
  provincia, display mode, migrazione del vero `slot.json`).

## Lavoro di repository già chiuso in questo giro

- Scheletro Rust-first: toolchain, `.editorconfig`, template PR/issue.
- Bots e supply chain: Dependabot, `deny.toml`, job cargo-deny e validazione agenti.
- Documentazione canonica ricostruita da git, claude-mem, track e apprendimenti.
- Skill/regole agenti in `docs/` caricate da Antigravity via manifest `.agents/`.
- Release nativa con asset embedded e percorsi portabili; workflow Electron rimosso.
- Ricerca ecosistema crate/tool in `docs/research/`.
