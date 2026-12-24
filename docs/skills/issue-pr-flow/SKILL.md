---
name: issue-pr-flow
description: "Create and prepare GeoNexus GitHub issues and pull requests: Italian issue templates, branch naming, PR checklist, Rust gates, migration track and frozen-TypeScript rules. Use when opening or reviewing issues and PRs."
---

# Issue e PR

## Quando usarla

Apertura/riadattamento di issue, preparazione di branch e PR, controllo dei criteri
di accettazione per il progetto GeoNexus.

## Issue

- Lingua: italiano. Template in `.github/ISSUE_TEMPLATE/` (bug, funzione).
- Una issue = un lavoro verificabile, con criteri di accettazione espliciti.
- Se la issue nasce per il vecchio stack TypeScript (`src/engine/*.ts`), riadattala
  al motore nativo in `native/` oppure proponi di chiuderla; non implementarla in TS.
- Non chiudere issue senza criteri di accettazione verificati.

## Branch e PR

1. Branch da `main` aggiornato: `feat/<nome>`, `fix/<nome>`, `docs/<nome>`.
2. Titolo PR in inglese, convenzionale: `feat: ...`, `fix: ...`, `docs: ...`,
   `chore: ...`.
3. Compila `.github/pull_request_template.md`: cosa cambia, tipo, gate, regole
   GeoNexus (TS intoccato, riga track per porting, docs aggiornate, nessuna
   dipendenza senza ok, verifica visiva Nicholas).
4. Esegui i gate in `native/` e riporta comandi + esito reale:
   `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`;
   per dipendenze/config anche `cargo deny check` e
   `python scripts/validate-agent-assets.py` se tocchi skill/regole.
5. Se il cambiamento è visibile, allega screenshot/passaggi (skill `visual-qa`).

## Regole

- Nessun commit, push, PR o merge senza richiesta esplicita di Nicholas.
- Nessun `Co-authored-by: Cursor` o trailer non richiesti.
- "Fatto" e verifica visiva/uditiva: solo Nicholas.
- Non allargare il perimetro della PR: una issue/stima, modifiche minime.
