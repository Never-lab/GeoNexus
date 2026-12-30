# Legacy TypeScript — removed

[Italiano](../LEGACY-TYPESCRIPT.md) · **English**

The old React/Electron game was frozen on 2026-12-24
([ADR 0001](../adr/0001-rust-only-typescript-frozen.md), Italian) and removed from the
repository on 2026-12-27 in commit `20ecc39`. The reference engine is the Rust one in
`native/`.

## What was removed

- `src/` — React 18 + Vite + Three.js frontend and `.ts` engine;
- `electron/` — Electron main and preload;
- `package.json`, `package-lock.json`, `vite.config.ts`, `tsconfig.json`, `index.html`;
- the old stack's `scripts/*.mjs` and `scripts/*.ps1`, including those that generated the
  data now in `native/assets/` (`export-world-2026.mjs`, `build-admin1.mjs`,
  `export-world-countries.mjs`);
- the `.github/workflows/build-windows.yml` workflow, already dropped on 2026-12-24.

## How to read it

The [migration track](../TRACK-MIGRAZIONE-NATIVA.md) and the inventories still cite files
and lines in `src/`. Read them from the git history, at the commit before the removal:

```powershell
git ls-tree -r --name-only "20ecc39^" src electron scripts
git show "20ecc39^:package.json"
```

## Rules

- Do not bring back TypeScript, Node or npm without explicit approval.
- An issue that only concerns the old stack is adapted to the native engine or closed.
- To regenerate the world data, first recover the script from the history or rewrite it:
  the repository currently has no generator.

## Why

- The old stack needed Electron/Vite/Node maintenance and had npm dependencies with known
  advisories.
- Keeping two implementations meant developing everything twice and watching them drift.
