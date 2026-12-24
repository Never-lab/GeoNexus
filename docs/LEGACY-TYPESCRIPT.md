# Legacy TypeScript — congelato

Data decisione: 2026-12-24. Decisione completa:
[adr/0001-rust-only-typescript-frozen.md](adr/0001-rust-only-typescript-frozen.md).

## Cosa è congelato

- `src/` — frontend React 18 + Vite + Three.js + engine `.ts` (fonte di riferimento
  per il porting 1-1);
- `electron/` — main/preload Electron;
- `package.json`, `package-lock.json`, `vite.config.ts`, `tsconfig.json`,
  `index.html`;
- `scripts/*.mjs`, `scripts/*.ps1` nati per il bundler/app Electron o per
  rigenerare dati ora embedded (`export-world-2026.mjs`, `build-admin1.mjs`,
  `generate-portraits-rgba.ps1`, `install-deps.ps1`, `setup-node.ps1`);
- il workflow `.github/workflows/build-windows.yml` è stato rimosso: nessuna build
  o release automatica del vecchio stack.

## Cosa significa congelato

- **Nessuna** nuova funzione, fix, refactor o aggiornamento dipendenze npm su questi
  file. Node/npm non sono richiesti per sviluppare o eseguire GeoNexus.
- Restano leggibili come **riferimento storico** per riga nel track di migrazione
  (`docs/TRACK-MIGRAZIONE-NATIVA.md`) e per i concetti non ancora portati.
- Non hanno bot dipendenze (Dependabot configurato solo per Cargo e GitHub Actions).
- Se un test/issue riguarda solo il vecchio stack, si riadatta al nativo o si chiude.

## Perché

- Il motore e la UI di riferimento sono ora Rust (`native/`, Bevy + egui); il
  vecchio stack richiedeva manutenzione Electron/Vite/Node e aveva dipendenze
  npm con advisory note.
- Evitare doppio sviluppo e deriva tra due implementazioni.

## Criteri per la rimozione fisica (non ancora eseguita)

La cancellazione di `src/`, `electron/` e dei file npm va fatta solo con ok
esplicito di Nicholas, dopo che tutti questi punti sono veri:

1. release nativa pubblicata da `.github/workflows/native-release.yml` e avviata
   con successo su una macchina Windows pulita (asset embedded e percorsi
   `saves/`/`_userdata/` accanto all'EXE verificati);
2. verifica visiva/uditiva di Nicholas sui blocchi nativi e sulla shell;
3. nessuna riga attiva del track di migrazione che richieda il sorgente web;
   eventuale track archiviato come storico;
4. decisione su come conservare la storia (il track e i doc datati restano).

Fino ad allora i file restano dove sono, inerti, per non rompere i riferimenti
storici e i paragoni 1-1.
