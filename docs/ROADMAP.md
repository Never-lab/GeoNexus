# Roadmap e lavoro aperto — 2026-12-24

Solo fatti tracciati: issue GitHub aperte, verifiche in attesa, residui dichiarati
nel track e nell'audit UI. Le priorità P1/P2/P3 sono quelle messe nelle issue, non
inventate qui.

## In attesa di Nicholas (bloccano la chiusura)

- **Verifica visiva e uditiva** dei Blocchi 1-4 e del restyle UI: pannelli Guerra,
  Governo/gabinetto/missioni, Diplomazia/Parlamento/Economia, shell, salvataggi,
  audio, mappa/globo. Solo Nicholas dichiara "fatto".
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

## Blocco 5 — allineamento al web `573eaa5` (checkpoint)

- Inventario e gap: `docs/track/blocco5-573eaa5-inventario.md` (50 concetti,
  27 gap: 9 P0, 14 P1, 4 P2).
- Checkpoint del 2026-12-24 (incluso nel commit): snapshot Day-0 sincronizzato,
  breakdown KPI/Laffer lato engine, fattori voto/vertici/trattati/news strutturate,
  musica procedurale, conferme modali a due passi, token HUD nel tema.
- Da completare: collegamento delle UI (HUD cliccabile/popover, Overview strip e
  catena causa-effetto, Laffer UI, Parlamento, flussi esteri), hover clear su
  drag/wheel, rifiniture tema/icone e verifica visiva/uditiva di Nicholas.

## Audit UI nativo (analisi statica)

`docs/track/ui-audit-2026-12-24.md` elenca difetti e polish con severità e sforzo:
- bug funzionali/UX (es. tab Intelligence vuota con selezione estera, inspector
  sintetico, dossier/nomina fuori standard modale, footer drawer);
- coerenza visiva/tema (colori off-palette, widget egui grezzi, progress bar);
- delta verso il web post-`573eaa5` (HUD cliccabile, ticker, rail, dock) e una
  checklist di 15 interventi ordinati.
Non è una verifica runtime: va tradotta in issue/PR sul motore Rust.

## Residui dichiarati nel track di migrazione

- Concetti marcati `non applicabile` con motivazione (FlagBadge, hatch guerra,
  emissive per-stato, CSS filter ritratti, ecc.) in
  [TRACK-MIGRAZIONE-NATIVA.md](TRACK-MIGRAZIONE-NATIVA.md).
- Verifica runtime dei percorsi non coperti da test automatici (modali, hover
  provincia, display mode, migrazione del vero `slot.json`).

## Lavoro di repository già chiuso in questo giro

- Scheletro Rust-first: toolchain, `.editorconfig`, template PR/issue.
- Bots e supply chain: Dependabot, `deny.toml`, job cargo-deny e validazione agenti.
- Documentazione canonica ricostruita da git, claude-mem, track e apprendimenti.
- Skill/regole agenti in `docs/` caricate da Antigravity via manifest `.agents/`.
- Release nativa con asset embedded e percorsi portabili; workflow Electron rimosso.
- Ricerca ecosistema crate/tool in `docs/research/`.
