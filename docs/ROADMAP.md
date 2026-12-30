# Roadmap e lavoro aperto — 2026-12-30

**Italiano** · [English](en/ROADMAP.md)

Solo fatti tracciati: issue GitHub aperte, verifiche in attesa, residui dichiarati
nel track e nell'audit UI. Le priorità P1/P2/P3 sono quelle messe nelle issue, non
inventate qui.

## In attesa di approvazione (bloccano la chiusura)

- **Verifica visiva e uditiva** dei Blocchi 1-5 e del restyle UI: pannelli
  Guerra, Governo/gabinetto/missioni, Diplomazia/Parlamento/Economia, shell, salvataggi,
  audio (musica 2 stem + SFX), mappa/globo, HUD/popover/ticker/Overview, Laffer,
  Negoziatore Trattati/Vertici/Storico, modali e shell flottante. Chi approva dichiara
  "fatto".
- **Prova su hardware audio reale** e dei 3 display mode / F11.
- **Apertura del repo in Antigravity** da parte del collega: preferenze
  Settings → Customizations con `AGENTS.md`, 6 skill e 7 regole caricate.

## Issue GitHub aperte

Elenco letto da `andreimariocojocaru/GeoNexus` il 2026-12-30: 15 issue.

**Da fare**

| Issue | Priorità | Tema |
|---|---|---|
| #84 | P1, bug | La cassa negativa viene azzerata ogni mese: il default sovrano non scatta |
| #85 | P1, bug | Gli effetti iniziali degli scenari spariscono il giorno 1 |
| #86 | P1, bug | I data center AI non pesano davvero sulla rete elettrica |
| #87 | P1, bug | Promesse e obiettivi si completano senza azioni del giocatore |
| #88 | P1, bug | Nessuna nazione IA dichiara guerra o cambia alleanza |
| #89 | P1 | Obiettivi, rivalità e ultimatum per le nazioni IA |
| #90 | P1 | Ciclo mensile di decisioni, spiegazione delle cause, finale di legislatura |
| #91 | P2 | Tutorial giocabile, salvataggio automatico, gioco in inglese |
| #92 | P2 | Documentazione: identità, direzione artistica, provenienza dei ritratti |

**Implementate, issue ancora aperte** (in attesa di verifica o chiusura)

- #28 mappa 2D, #30 globo 3D, #32 difesa in pace, manovra e stinger audio;
- #58, #59, #60: transizione globo↔mappa, trade-off del gabinetto, rapporto trimestrale
  (PR #72).

**Ombrello:** #18, funzioni mancanti nel gioco.

## Blocco 5 — allineamento al web `573eaa5` (commit `e5deb6b`)

- Inventario e gap: `docs/track/blocco5-573eaa5-inventario.md` (50 concetti,
  27 gap: 9 P0, 14 P1, 4 P2; stato implementazione in §5).
- Implementato e committato in `e5deb6b` sopra `1019d7d` (gate: 304 test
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
- Residui: verifica visiva/uditiva; CO2 non esposto → `Prezzo Elettricità`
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
runtime: la verifica visiva/uditiva è di chi approva.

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
