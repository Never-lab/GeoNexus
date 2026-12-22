# GeoNexus 2026 — Simulatore Geopolitico Globale

Simulatore geopolitico, economico, energetico e parlamentare ambientato nel 2026, con **mappa strategica piana in stile Hearts of Iron IV** e **Globo 3D cartografico** selezionabile con un clic.

## Avvio

Su Windows scarica `GeoNexus-2026-<versione>-portable.exe` dalla [pagina Releases](https://github.com/andreimariocojocaru/GeoNexus/releases/latest) e fai doppio clic. Non serve Node, npm né uno script di avvio.

Per sviluppare dal sorgente serve **Node.js 20+**:

```bash
npm install
npm run dev:web   # Avvia nel browser (http://localhost:5173)
# oppure:
npm run dev       # Compila e avvia come app desktop Electron
```

## Comandi Rapidi in Gioco
- **Trascina col mouse** (o `WASD` / frecce) per spostarti sulla mappa, **rotella** per zoomare sul cursore.
- **Clicca qualsiasi nazione** (173 stati sovrani reali) per ispezionarla o avviare azioni diplomatiche.
- **In basso a destra**: passa tra **Mappa** (stile HOI4 con rilievi 3D e bande di confine) e **Globo 3D**, oppure cambia vista (*Politica, PIL/cap, Energia, Stabilità, Diplomazia, Inflazione*).
- **`Spazio`**: Pausa / Riprendi simulazione.
- **`1`, `2`, `3`, `4`**: Velocità simulazione (`1x`, `2x`, `4x`, `8x`).
- **`Esc`**: Chiudi pannelli/modali aperti.

## Funzionalità Principali
- **Mappa Strategica stile Hearts of Iron IV + Globo 3D**: confini ad alta definizione (`50m`), rilievi topografici con ombreggiatura direzionale, bande interne colorate di frontiera, oceani con fondali costieri, etichette cartografiche e rotte commerciali/energetiche/belliche.
- **Economia a Effetto Farfalla & Rete Elettrica**: 6 aliquote fiscali, 7 voci di spesa pubblica, debito/PIL & spread dinamici, 8 filiere produttive reali, centrali elettriche (Nucleare SMR, Gas, Solare, Eolico, Idro, Carbone).
- **Politica Interna, Parlamento & Opposizione**: emiciclo parlamentare SVG interattivo, proiezione voto legge con negoziato concessioni, 7 gruppi sociali con scioperi, elezioni e **Modalità Opposizione** completa.
- **Diplomazia Globale & IA Autonoma**: 11 azioni diplomatiche, alleanze (UE, NATO, G7, BRICS+, ASEAN, MERCOSUR), conflitti attivi, progetto **Federazione Europea** e agenzia stampa globale.
- **Salvataggi**: salvati in `saves/` su Electron oppure automaticamente in `localStorage` nel browser.

## Script Utili
```bash
npm run typecheck  # Controllo TypeScript
npm test           # Suite test Vitest
npm run build:web  # Build di produzione in dist/
npm run dist:win   # EXE Windows: portable e installer NSIS in release/
```

Gli eseguibili non sono firmati. Su Windows SmartScreen può chiedere conferma al primo avvio.

## Documentazione
- [Architettura](docs/ARCHITECTURE.md)
- [Build e CI](docs/BUILD.md)
- [Grafo del progetto](docs/GRAPH.md)

La Action `Build Windows EXE` produce gli artefatti `geonexus-windows-exe` su push a `main`, sulle pull request e su avvio manuale. Un tag `v*` uguale alla versione in `package.json` pubblica gli stessi EXE nella GitHub Release.
