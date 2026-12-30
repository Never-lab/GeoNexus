# Legacy TypeScript — rimosso

**Italiano** · [English](en/LEGACY-TYPESCRIPT.md)

Il vecchio gioco React/Electron è stato congelato il 2026-12-24
([adr/0001-rust-only-typescript-frozen.md](adr/0001-rust-only-typescript-frozen.md))
e tolto dal repository il 2026-12-27 con il commit `20ecc39`. Il motore di riferimento
è quello Rust in `native/`.

## Cosa è stato rimosso

- `src/` — frontend React 18 + Vite + Three.js e motore `.ts`;
- `electron/` — main e preload Electron;
- `package.json`, `package-lock.json`, `vite.config.ts`, `tsconfig.json`, `index.html`;
- gli script `scripts/*.mjs` e `scripts/*.ps1` del vecchio stack, compresi quelli che
  generavano i dati ora in `native/assets/` (`export-world-2026.mjs`,
  `build-admin1.mjs`, `export-world-countries.mjs`);
- il workflow `.github/workflows/build-windows.yml`, già tolto il 2026-12-24.

## Come consultarlo

Il [track di migrazione](TRACK-MIGRAZIONE-NATIVA.md) e gli inventari citano ancora file
e righe di `src/`. Si leggono dalla storia git, dal commit precedente alla rimozione:

```powershell
git ls-tree -r --name-only "20ecc39^" src electron scripts
git show "20ecc39^:package.json"
```

## Regole

- Non reintrodurre TypeScript, Node o npm senza ok esplicito.
- Un'issue che riguarda solo il vecchio stack si riadatta al nativo o si chiude.
- Per rigenerare i dati del mondo serve prima recuperare lo script dalla storia, oppure
  riscriverlo: oggi nel repository non c'è un generatore.

## Perché

- Il vecchio stack richiedeva manutenzione Electron/Vite/Node e aveva dipendenze npm con
  advisory note.
- Tenere due implementazioni significava sviluppare due volte e vederle divergere.
