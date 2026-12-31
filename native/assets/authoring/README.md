# Asset 3D originali GeoNexus: processo e censimento

La regola vincolante è in `AGENTS.md` («Processo asset 3D»). Qui ci sono i
comandi, i budget e lo stato di ogni asset.

## Le cinque fasi

Servono CADCraft e TextureCraft, dichiarati in un `opencode.json` locale (non
versionato): il kit li avvia senza finestre e a bassa priorità, puntandoli al
checkout da cui gira. `.tcraft`, render dei giri e `_texturecraft.glb` restano
locali perché si rigenerano; il GLB finale è in `src/assets/models/`.

Da `native/`, con `<slot>` = `hydro`, `wind`, …:

```powershell
python tools/asset_<slot>.py plan                      # 1. planimetria CADCraft -> DXF + PNG
python tools/asset_<slot>.py geometry --label pass1    # 2-3. geometria dal DXF + render del giro
python tools/asset_<slot>.py texture                   # 4. UV, PBR, AO in TextureCraft
python tools/asset_<slot>.py import                    # 5. copia in src/assets/models/
```

- La pianta è 100×100 unità, **y verso l'alto = -Z** nel gioco; le altezze stanno
  in una sezione disegnata a destra della pianta (x > 100). Lo script legge le
  quote dal DXF: per cambiare forma si modifica `PLAN` e si rilancia `plan`.
- I tre giri (`pass1`, `pass2`, `pass3`) producono fronte, retro e una miniatura
  `_map.png` con camera ripida: è quella che dice se l'asset si legge in partita.
- Un asset nuovo: copiare `tools/asset_wind.py`, cambiare `PLAN` e `build()`,
  aggiungere lo slot a `ORIGINAL_MODELS` (`world3d/models.rs`), l'`embedded_asset!`
  in `main.rs` e la riga nel test `original_models_are_self_contained_…`.
- `tools/asset_kit.py` contiene la parte comune (solo libreria standard Python).

## Specifiche

| Voce | Valore |
|---|---|
| Ingombro | 1×1 in pianta, altezza ≤ 1, base a `Y=0`, fronte verso `+Z` (y basse in pianta): è il lato che vede la camera |
| Miniatura ripetuta molte volte | 300–2.000 triangoli, 1–8 materiali |
| Modello eroe (≤ ~10 istanze) | fino a 4.000 triangoli, fino a 12 materiali |
| Texture | 512 px per materiale, incorporate nel GLB, nessuna URI esterna |
| Parti mobili | materiali dedicati, riseparate in nodi `rotor_N` che girano su Z locale |

Insidie già incontrate:

- L'export TextureCraft **fonde tutti i nodi**: senza `split_rotors` le pale si
  fermano e nessun errore lo segnala. Ora lo controlla un test sul file reale.
- AO a raggio lungo sporca le creste sottili: il kit usa raggio 0,12 e antialiasing 4.
- I render hanno sfondo scuro, la mappa è chiara: una base chiara sotto volumi bianchi
  sembra leggibile nei render e si impasta in gioco. Base più scura degli edifici.
- Il GLB sostituisce **tutto** il modello procedurale, compresi vapore, colori
  amico/nemico, blackout e altezza variabile: vanno riagganciati nel motore.
- TextureCraft comprime le UV che escono da 0–1: sul globo la U arrivava a metà e
  comparivano continenti fantasma. `globe` si importa dalla mesh non texturizzata.

Resa comune (la applica `tools/asset_kit.py`, non i singoli script): `muted` spegne
le vernici, `weathering` aggiunge sporco, colature e bordi consumati. Gli asset che
passano `soil="#…"` a `run_pipeline` ricevono anche un piano `Ground` con suolo e
ombra propria, allineata al sole fisso della mappa. `tools/asset_nuclear.py` fa
passare il nucleare per le stesse fasi `texture` e `import`.

## Censimento (2026-12-29)

«Approvazione visiva» = manca il giudizio di Nicholas in partita.

**Standard di ogni modello:** lato lungo di circa 1 unità, base a Y=0, fronte verso
−Z per i mezzi, vernici spente. La dimensione in gioco si cambia solo in
`map_size` (`src/world3d/mod.rs`).

### Fatti con il processo e inclusi nell'eseguibile

| Slot | Triangoli | Stati di gioco | Da fare |
|---|---:|---|---|
| `nuclear` | 3.662 | vapore dalle due torri | geometria scritta a mano, non letta dal DXF |
| `hydro` | 3.808 | — | approvazione visiva |
| `wind` | 2.842 | 3 rotori animati | approvazione visiva |
| `gas` | 3.604 | — | ventole del condensatore ferme |
| `coal` | 3.018 | fumo dal camino | approvazione visiva |
| `solar` | 1.718 | — | approvazione visiva |
| `city_skyline` | 2.262 | blackout (materiale `Light`), altezza per PIL | approvazione visiva |
| `ai_datacenter` | 3.828 | attivo/standby (`LightCyan`, `LightViolet`), anello pulsante | approvazione visiva; provare standby e Globo |
| `carrier` | 702 | anello d'allerta e radar aggiunti dal motore | approvazione visiva |
| `airliner` | 700 | slot nuovo | guardarlo da vicino in gioco |
| `drone` | 966 | slot nuovo, elica `rotor_0`; usato nei raid di droni | prova in gioco |
| `construction` | 1.890 | slot nuovo; sostituisce ogni centrale o data center in costruzione | approvazione visiva |
| `port` | 2.694 | slot nuovo; uno per il giocatore, accostato alla costa vicino alla prima rotta navale | approvazione visiva |
| `globe` | 1.280 | UV equirettangolari; oceano WGSL e Blue Marble restano nel motore | approvazione visiva in gioco |

`globe` è l'eccezione dimensionale alla miniatura 1×1: la mesh ha raggio `2.0`,
coordinate geografiche e normali piatte; paesi, picking, etichette, acqua animata
e nuvole restano sistemi del motore. Il generatore `tools/asset_globe.py` legge il
raggio dal DXF e verifica anche winding e cucitura dell'antimeridiano.

### Fatto in Blender dal collaboratore: non rifare

`soldier`: il file del collaboratore è `soldier/soldier_before.glb`, quello in gioco lo genera
`tools/standardize_models.py` (fronte, misura, colori, pannelli amico/nemico) senza toccare la
geometria.

### Rifatti per la v1.12.0 (issue #246): importati, manca l'approvazione visiva in partita

Planimetria, script e texture del processo comune; gli scafi e i blocchi inclinati stanno in
`tools/vehicle_kit.py`. I modelli Blender precedenti restano in `<slot>/<slot>_before.glb`.

| Slot | Triangoli | Materiali | Stati di gioco |
|---|---:|---:|---|
| `cargo_ship` | 1.749 | 8 | — |
| `tanker` | 1.783 | 7 | slot nuovo al posto della mesh procedurale; il motore lo ingrandisce di 1,32 (`TANKER_SCALE`) per tenere la misura di prima |
| `cruise_ship` | 1.826 | 8 | — |
| `frigate` | 871 | 7 | — |
| `tank` | 1.916 | 6 | `IdPanel` amico/nemico su tetto e fianchi della torretta |
| `fighter` | 632 | 6 | `IdPanel` amico/nemico su estremità di ali e derive; ugello acceso (`Burner`) |
| `tank_enemy` | 1.986 | 5 | `IdPanel` su freccia del tetto, «occhi» e fari |
| `fighter_enemy` | 942 | 6 | `IdPanel` su ali, derive, «occhi» e testate; due ugelli accesi (`Burner`) |

`tank_enemy` e `fighter_enemy` sono i modelli del nemico, più aggressivi; `tank` e `fighter`
quelli del giocatore e degli alleati. Nelle guerre fra altri Paesi il motore considera nemico
l'attaccante.

### Soldato rifatto (issue #246): fase 4, non ancora importato

`soldier` (985 triangoli, 5 materiali) e `soldier_enemy` (1.110, 4 materiali) sostituiranno il modello
Blender da 9.104 triangoli; `asset_soldier_enemy.py` riusa il corpo di `asset_soldier.py`. `IdPanel`
colora elmo e spalle. In fase 5 servono lo slot `soldier_enemy` e `map_size::SOLDIER` da 0,30 a 0,12:
oggi il soldato è alto il 60% della lunghezza del carro. Fino ad allora in gioco resta il precedente.

### Vernici di guerra (issue #246): fase 4, non ancora importate

`tools/war_paint.py` dà a carri, caccia, drone, fregata, portaerei e soldati superfici dipinte
(mimetica a chiazze per il giocatore, a schegge per il nemico; lamiere rivettate, ruggine, scrostature,
fango dal suolo). La geometria non cambia. Le immagini `_surfaces/war_*` si rigenerano da sole:
cancellarle dopo aver cambiato una ricetta. Oggi il motore sostituisce tutto il materiale `IdPanel`:
in fase 5 deve cambiarne solo la tinta, altrimenti il pannello amico/nemico resta piatto.

### Restano procedurali

| Asset | Perché |
|---|---|
| `missile` | mesh scolpita recente, leggibile alla scala della mappa |
| Rilievi, costa, scie, fumo, archi | terreno ed effetti del motore: fuori da questo processo |

### Stati di gioco sui GLB

- Un materiale il cui nome comincia per `Light` si spegne in blackout (città) e in
  standby (data center): il motore lo sostituisce (`GlbLightsOff`). In blackout si scuriscono anche `Glass*`, `Window*`, `Stone*` e
  `Terracotta*` della città.
- I nodi `rotor_*` girano su Z locale.
- Bocche di fumo e vapore (`plume_vents`) e punta dell'albero della portaerei
  (`CARRIER_MAST`) sono coordinate del modello: se cambia la planimetria vanno
  aggiornate in `world3d/models.rs`.

## Versioni precedenti conservate

- `nuclear/nuclear_before.glb` — primo prototipo del nucleare.
- `gas/gas_before.glb` — capannone Kenney CC0 originale, mai caricato dal gioco.
- `wind/wind_before.glb` — KayKit CC0 originale, una sola turbina.
- `coal/`, `solar/`, `city_skyline/`, `ai_datacenter/` `*_before.glb` — modelli CC0
  KayKit e Kenney, mai caricati dal gioco. Testo della licenza: `LICENSE-CC0-1.0.txt`.
