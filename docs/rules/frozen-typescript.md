---
trigger: always_on
description: "Il frontend TypeScript e il packaging npm/Electron sono congelati: nessuna modifica, nessun npm install/update/fix, nessun nuovo file in src/ o electron/."
---

# TypeScript congelato

- `src/`, `electron/`, `package.json`, `package-lock.json`, `vite.config.ts`,
  `tsconfig.json`, `index.html` e gli script legacy `.mjs`/`.ps1` sono solo
  riferimento storico per il porting 1-1.
- Non modificarli, non crearne di nuovi, non eseguire `npm install`, `npm update`,
  `npm audit fix` o build npm/Electron.
- Se un compito sembra richiedere una modifica web, fermati: o si porta il concetto
  in Rust (`native/`) registrandolo nel track, oppure si chiede a chi approva.
- Le issue scritte per il vecchio stack vanno riadattate al nativo o chiuse, non
  risolte nel TypeScript.
