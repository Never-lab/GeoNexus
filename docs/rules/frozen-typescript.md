---
trigger: always_on
description: "Rinvia ad AGENTS.md punto 2: il frontend TypeScript e il packaging npm/Electron sono congelati."
---

# TypeScript congelato

Tutte le regole sono in [`../AGENTS.md`](../AGENTS.md), punto 2. Questa regola
Antigravity le riferisce per trigger sempre attivo; non contiene regole
aggiuntive.

Il frontend TypeScript e il packaging npm/Electron sono congelati: nessuna
modifica, nessun `npm install`/`npm update`/`npm audit fix`, nessun nuovo file
in `src/` o `electron/`. Se un compito sembra richiedere una modifica web, fermati
e chiedi a chi approva.
