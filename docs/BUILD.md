# Build e CI

## Requisiti

- Node.js 20 o successivo. La CI usa Node 22.
- Windows x64 per produrre gli EXE. Il gioco web si costruisce anche altrove con `npm run build:web`.

Su npm 11 gli script di installazione delle dipendenze sono bloccati finché non sono in `allowScripts`. Questo repo consente `electron` e `esbuild`, così `npm ci` scarica il binario di Electron.

## Comandi

```bash
npm ci
npm run typecheck
npm test
npm run build:web
npm run dist:win
```

`dist:win` scrive in `release/`:

- `GeoNexus-2026-<versione>-portable.exe` — un solo file, senza installazione
- `GeoNexus-2026-<versione>-setup.exe` — installer NSIS per utente, cartella modificabile
- `win-unpacked/` — cartella dell'app non compressa, usata dallo smoke test

Gli EXE non sono firmati. electron-builder 26 firma solo se trova un certificato; in CI `CSC_IDENTITY_AUTO_DISCOVERY=false` evita la ricerca automatica. Non serve un certificato.

## Cosa entra nell'EXE

electron-builder include `dist/`, `electron/` e `package.json`. Il renderer è già un bundle Vite, quindi le dipendenze di produzione non servono a runtime.

L'output degli installer è `release/`, non `dist/`: `dist/` resta la build web di Vite. electron-builder userebbe `dist` come default e sovrascriverebbe quella cartella.

## Smoke test

Il processo principale accetta `--smoke-test=<cartella>`. Apre la finestra, controlla titolo e root React, clicca "Inizia Simulazione", apre Politica e scrive `smoke_result.json` più tre PNG. Esce con codice diverso da 0 se il renderer segnala errori.

```powershell
$exe = "release\win-unpacked\GeoNexus 2026.exe"
& $exe --smoke-test="$PWD\release\smoke"
```

## GitHub Actions

Workflow: `.github/workflows/build-windows.yml`.

Parte su push a `main`, sulle pull request, sui tag `v*` e con `workflow_dispatch`. Il job `windows-exe` gira su `windows-latest`:

1. `npm ci`
2. typecheck e test
3. `npm run dist:win`
4. smoke test sull'EXE unpacked e sul portable
5. upload dell'artefatto `geonexus-windows-exe` con i due EXE, conservazione 14 giorni
6. se il run parte da un tag `v*` uguale alla versione in `package.json`, pubblica portable e setup nella GitHub Release

Gli artefatti si scaricano dalla pagina della run, sezione Artifacts. La Release resta la pagina da cui un utente scarica l'EXE.

## Avvio locale senza CI

- Windows, senza Node: scarica il portable dalla GitHub Release e fai doppio clic.
- Browser: `npm run dev:web`, poi `http://localhost:5173`.
- Desktop da sorgente: `npm run dev`.
- Il server Vite non osserva `_userdata/`, `_cache/`, `_runtime/`, `saves/` e `release/`, così Electron può scrivere il profilo mentre `dev:web` è acceso.

## Node 26 e extract-zip

Su Node 26.12, `extract-zip` usato da Electron può fermarsi dopo il primo file dello zip e lasciare `node_modules/electron/dist` incompleto. Se succede, usare Node 22, oppure estrarre a mano lo zip dalla cache di Electron in `node_modules/electron/dist` e scrivere `electron.exe` in `node_modules/electron/path.txt`.
