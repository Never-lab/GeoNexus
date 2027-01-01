# Documentazione GeoNexus

**Italiano** · [English](en/README.md)

Indice unico del reparto documentazione. Il motore di riferimento è quello Rust in
`native/`; il vecchio frontend TypeScript è stato rimosso e resta nella storia git
(vedi [LEGACY-TYPESCRIPT.md](LEGACY-TYPESCRIPT.md)).

## Documenti canonici (da leggere per primi)

| Documento | Cosa contiene |
|---|---|
| [STATUS.md](STATUS.md) | Fotografia dello stato attuale: cosa funziona, cosa è in attesa di verifica, limiti |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Architettura del motore Rust/Bevy/egui: moduli, dati, flussi, salvataggi |
| [BUILD.md](BUILD.md) | Prerequisiti, comandi locali, CI, release nativa, troubleshooting |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Regole di lavoro, flusso issue/branch/PR, gate obbligatori |
| [DEPENDENCIES.md](DEPENDENCIES.md) | Dipendenze Cargo, tooling, politica aggiornamenti e sicurezza |
| [ROADMAP.md](ROADMAP.md) | Issue aperte, verifiche in attesa e prossimi passi tracciati |
| [LEGACY-TYPESCRIPT.md](LEGACY-TYPESCRIPT.md) | Cosa è stato rimosso, perché e come consultarlo |
| [ART-DIRECTION.md](ART-DIRECTION.md) | Direzione artistica unica War Room 2026 |
| [BLENDER-ASSETS-GUIDE.md](BLENDER-ASSETS-GUIDE.md) | Come sostituire i modelli 3D con file `.glb` propri |
| [Asset 3D originali](../native/assets/authoring/README.md) | Processo obbligatorio e censimento dei modelli |
| [GRAPH.md](GRAPH.md) | Come rigenerare e interrogare il grafo del progetto |
| [rules/asset-e-motore.md](rules/asset-e-motore.md) | Modelli 3D nel motore: misure, limiti di peso, condivisione, distanze |
| [rules/performance.md](rules/performance.md) | Budget e regole per FPS, frame time, simulazione, memoria, asset e I/O |

## Agenti

| File | Ruolo |
|---|---|
| [`../AGENTS.md`](../AGENTS.md) | Regole sempre attive per qualsiasi agente (OpenCode, Antigravity, Claude) |
| [AGENT-SETUP.md](AGENT-SETUP.md) | Come il collega su Antigravity carica skill e regole; troubleshooting |
| [rules/](rules/) | Regole con trigger Antigravity (`docs/rules/*.md`) |
| [skills/](skills/) | Skill operative (`docs/skills/<nome>/SKILL.md`) |
| Active manifest | `.agents/rules.json`, `.agents/skills.json` (caricano `docs/rules` e `docs/skills`) |

## Migrazione e specifiche

- [TRACK-MIGRAZIONE-NATIVA.md](TRACK-MIGRAZIONE-NATIVA.md) — registro 1-1 del porting
  web → Rust per i Blocchi 1-5 (storico, aggiornato durante il porting).
- [track/](track/) — inventari e audit di supporto (incluso l'audit UI del 2026-12-24).
- [UI-NATIVE-2026-12-24.md](UI-NATIVE-2026-12-24.md) — piano a settori della UI nativa.
- [UI-NATIVE-MAP-SPEC.md](UI-NATIVE-MAP-SPEC.md) — spec grafica mappa/globo dal web.
- [UI-NATIVE-SHELL-SPEC.md](UI-NATIVE-SHELL-SPEC.md) — spec shell (HUD, rail, drawer, modali).
- [research/2026-12-24-ecosystem-tools.md](research/2026-12-24-ecosystem-tools.md) —
  valutazione crate/tooling per il motore Rust.
- [research/bevy-problemi.md](research/bevy-problemi.md) — registro dei problemi Bevy:
  versione, caso minimo, aggiramento e segnalazione upstream.
- [research/2026-12-30-bench-reference.md](research/2026-12-30-bench-reference.md) —
  prima misura di riferimento delle scene `--bench`.
- [research/2026-12-30-opening-budgets.md](research/2026-12-30-opening-budgets.md) —
  saldi iniziali delle grandi economie: fonte FMI, metodo e risultati.

## Analisi critica e competitor

- [ANALISI-CRITICA.md](ANALISI-CRITICA.md) — rischi visivi, tecnici e di game design del motore nativo.
- [ANALISI-GEOPLANETICAL.md](ANALISI-GEOPLANETICAL.md) — confronto competitivo con Geoplanetical e posizionamento di GeoNexus.

## Decisioni (ADR)

- [adr/0001-rust-only-typescript-frozen.md](adr/0001-rust-only-typescript-frozen.md)
- [adr/0002-antigravity-agent-assets.md](adr/0002-antigravity-agent-assets.md)
- [adr/0003-performance-memoria.md](adr/0003-performance-memoria.md)

## Documenti storici

Questi file sono conservati come evidenza del lavoro passato; non descrivono
necessariamente lo stato attuale. Portano un banner in testa.

- [AUDIT-2026-12-22.md](AUDIT-2026-12-22.md)
- [BACKLOG-2026-12-22.md](BACKLOG-2026-12-22.md)
- [GUERRA-STATO-2026-12-22.md](GUERRA-STATO-2026-12-22.md)
- [GRAFICA-STATO-2026-12-24.md](GRAFICA-STATO-2026-12-24.md)

## Immagini storiche

Screenshot di sessioni chiuse (2026-12-24 / 2026-12-27): vedi [`_storico/`](_storico/).

## Italiano e inglese

L'italiano è la lingua principale: si scrive e si aggiorna prima lì. `docs/en/`
contiene la versione inglese dei documenti utili a chi non legge l'italiano; se le due
versioni non coincidono, vale quella italiana.

| Italiano | Inglese |
|---|---|
| [`../README.md`](../README.md) | [`../README.en.md`](../README.en.md) |
| [README.md](README.md) | [en/README.md](en/README.md) |
| [STATUS.md](STATUS.md) | [en/STATUS.md](en/STATUS.md) (sintesi, senza il diario delle sessioni) |
| [ARCHITECTURE.md](ARCHITECTURE.md) | [en/ARCHITECTURE.md](en/ARCHITECTURE.md) |
| [BUILD.md](BUILD.md) | [en/BUILD.md](en/BUILD.md) |
| [CONTRIBUTING.md](CONTRIBUTING.md) | [en/CONTRIBUTING.md](en/CONTRIBUTING.md) |
| [DEPENDENCIES.md](DEPENDENCIES.md) | [en/DEPENDENCIES.md](en/DEPENDENCIES.md) |
| [ROADMAP.md](ROADMAP.md) | [en/ROADMAP.md](en/ROADMAP.md) |
| [LEGACY-TYPESCRIPT.md](LEGACY-TYPESCRIPT.md) | [en/LEGACY-TYPESCRIPT.md](en/LEGACY-TYPESCRIPT.md) |
| [AGENT-SETUP.md](AGENT-SETUP.md) | [en/AGENT-SETUP.md](en/AGENT-SETUP.md) |
| [BLENDER-ASSETS-GUIDE.md](BLENDER-ASSETS-GUIDE.md) | [en/BLENDER-ASSETS-GUIDE.md](en/BLENDER-ASSETS-GUIDE.md) |
| [GRAPH.md](GRAPH.md) | [en/GRAPH.md](en/GRAPH.md) |

Restano solo in italiano: track, inventari, audit, piani, documenti storici, regole e
skill degli agenti, direzione artistica e censimento degli asset.

## Regole di manutenzione della documentazione

1. Ogni modifica di stato aggiorna `STATUS.md` e, se è un porting, la riga nel track.
2. I fatti si scrivono con fonte verificabile (file, commit, comando, issue).
3. Non si dichiara "fatto" o "verificato" ciò che non è stato eseguito in sessione;
   la verifica visiva/uditiva e la dichiarazione finale restano di chi approva.
4. I documenti datati non si cancellano: si spostano in storico o si aggiunge un banner.
5. Le decisioni architetturali nuove vanno in `docs/adr/NNNN-titolo.md`.
6. La ricerca su dipendenze/crate va in `docs/research/` con data e fonti.
7. Chi cambia un documento con versione inglese aggiorna `docs/en/` nella stessa PR.
