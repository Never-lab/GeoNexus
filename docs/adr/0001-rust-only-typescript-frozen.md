# ADR 0001 — Solo motore Rust, TypeScript congelato

- Data: 2026-12-24
- Stato: accettata da Nicholas (direttiva di sessione: lavorazioni e revisioni sul
  motore Rust, evitare manutenzione e supporto TypeScript)

## Contesto

GeoNexus nasce come app React/Vite/Electron con engine TypeScript (`src/`). Il
porting nativo Bevy/egui (`native/`) ha coperto i Blocchi 1-4, la shell, la mappa,
il globo e i salvataggi; il codice TypeScript richiede manutenzione Node/Electron,
ha dipendenze npm con advisory ed è ormai solo riferimento per i confronti 1-1.

## Decisione

1. `native/` (Rust, Bevy 0.20.1, bevy_egui 0.43.2) è l'unico bersaglio di sviluppo,
   fix, refactor e release.
2. Il TypeScript è **congelato** come riferimento storico e fonte di riga per il
   track di migrazione: nessuna modifica, nessun aggiornamento npm, nessun bot npm.
3. La CI attiva è `native.yml`; la release passa a `native-release.yml` (EXE
   nativo). Il workflow Electron `build-windows.yml` è rimosso.
4. La rimozione fisica dei file TypeScript è un passo successivo, subordinato ai
   criteri elencati in `docs/LEGACY-TYPESCRIPT.md` e a ok esplicito di Nicholas.

## Conseguenze

- Chi sviluppa usa Rust (`rust-toolchain.toml`, comandi in `docs/BUILD.md`).
- Le issue sul vecchio stack vanno riadattate al nativo o chiuse.
- Il binario nativo deve essere autonomo: asset embedded e percorsi scrivibili
  portabili (`saves/`, `_userdata/` accanto all'EXE release).
- I documenti storici non si cancellano: restano con banner e indice.
