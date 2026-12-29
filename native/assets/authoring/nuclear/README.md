# Centrale nucleare originale — AI Concept 01

Primo prototipo di asset 3D originale per GeoNexus, creato con un flusso
**CADCraft + Python**: CADCraft contiene il layout del sito, mentre il generatore
Python costruisce geometria, normali e materiali glTF senza dipendenze esterne.

## File

| File | Ruolo |
|---|---|
| `nuclear_site_plan.dxf` | Pianta CAD 100×100 modificabile in CADCraft |
| `nuclear_site_plan.png` | Anteprima della pianta con layer tematici |
| `nuclear_preview.png` | Render finale con normali morbide e antialiasing 2× |
| `nuclear_preview_before.png`, `nuclear_preview_loop1.png`, `nuclear_preview_loop2.png` | Confronto dei passaggi di pulizia |
| `nuclear_before.glb` | Versione iniziale conservata per confronto/rollback |
| `../../../tools/generate_nuclear_asset.py` | Sorgente rigenerabile del modello |
| `../../../src/assets/models/nuclear.glb` | Modello texturizzato incluso nell'eseguibile |

Il modello comprende due torri di raffreddamento iperboliche aperte, cupola e
contenimento del reattore, sala turbine con copertura a due falde, vetrate,
condotti, piazzale elettrico, trasformatori e segnaletica di sicurezza.

## Specifiche

- **3.662 triangoli**, sotto il tetto specifico di 3.800 per questo modello eroe;
  il riferimento 300–2.000 resta preferibile per gli asset molto ripetuti.
- **10 materiali PBR**, nessuna texture o URI esterna.
- **121.436 byte**, glTF Binary 2.0 auto-contenuto.
- Coordinate glTF **Y-up**, base a `Y=0`, bounds `0,98×0,765×0,98`.
- Asset originale generato localmente: nessun modello o texture di terzi.

## Rigenerazione

Da `native/`:

```powershell
python tools/generate_nuclear_asset.py
```

Il comando riscrive `models/nuclear.glb` e questa anteprima, poi valida struttura
GLB, indici, limiti geometrici e budget poligonale. Le torri usano 40 segmenti
radiali, 12 anelli e una curva iperbolica analitica; la cupola usa 32 segmenti e
6 anelli. L'anteprima interpola le stesse normali del GLB e applica downsampling
2×. Al riavvio, Bevy carica il file attraverso lo slot `blender://nuclear.glb`
già registrato dal motore.

Per una build release, copiare `nuclear.glb` nella cartella `models/` accanto
all'eseguibile. La verifica della resa dentro la scena di gioco resta manuale.

## Limiti del prototipo

- CADCraft è usato per la pianta 2D, non come generatore di solidi o esportatore
  GLB; non risulta un'installazione Blender disponibile sulla macchina.
- Il modello è statico e non include vapore animato o texture fotografiche.
- L'override delle centrali è agganciato alla **Mappa 2.5D** nel codice corrente;
  i marker delle centrali sul Globo usano un percorso di rendering separato.
