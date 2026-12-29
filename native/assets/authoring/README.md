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

## Censimento (2026-12-29)

«Procedurale» = scatole e cilindri generati in Rust (`world3d/sculpt.rs`,
`models.rs`). I GLB CC0 in `src/assets/models/` non elencati come originali sono
nell'eseguibile ma **nessun codice li carica**.

### Fatti con il processo

| Slot | Triangoli | Stato | Da fare |
|---|---:|---|---|
| `nuclear` | 3.662 | in gioco | manca il vapore animato (il procedurale lo aveva); geometria scritta a mano, non letta dal DXF |
| `hydro` | 3.808 | in gioco | approvazione visiva |
| `wind` | 2.842 | in gioco, 3 rotori animati | approvazione visiva |
| `gas` | 3.604 | in gioco | approvazione visiva; ventole del condensatore ferme |

### Da rifare, in ordine di priorità

| # | Slot | Oggi in gioco | Problema | Stati da conservare |
|---|---|---|---|---|
| 1 | `city_skyline` | 4 parallelepipedi + antenna | è l'asset più visto: ogni capitale | blackout, altezza per PIL (oggi il GLB li perderebbe) |
| 2 | `coal` | 1 scatola + 1 cilindro | il più povero degli impianti | fumo |
| 3 | `solar` | 4 pannelli su cubi | leggibile ma spoglio | — |
| 4 | `ai_datacenter` | scatola + cilindro neon + anello | asset chiave dello scenario AI, anche sul Globo | attivo/standby, cantiere |
| 5 | `carrier` | scafo scolpito + ponte a scatola | scafo buono, sovrastruttura povera | anello d'allerta, radar |
| 6 | `tank` | scafo e torretta scolpiti + scatole | cingoli a scatola | mimetica amico/nemico |
| 7 | `frigate` | scafo scolpito + scatole | ponte povero | anello d'allerta, radar |
| 8 | `cargo_ship` | scafo + 2 blocchi container | blocchi uniformi, molte istanze: tenersi leggeri | — |

### Da non rifare per ora

| Asset | Perché |
|---|---|
| `fighter` | mesh scolpita con livrea, calotta e postbruciatori; la perdita di amico/nemico costerebbe più del guadagno |
| Rilievi, costa, acqua, confini | sono terreno generato, non asset: fuori da questo processo |
| Scie, onde d'urto, fumo, archi | effetti del motore |

### Cosa manca del tutto

| Asset | Perché serve |
|---|---|
| Aereo di linea (`airliner`) | esiste solo procedurale e **non ha uno slot GLB** |
| Drone d'attacco | gli attacchi con droni usano il modello del caccia |
| Cantiere | oggi è solo un anello ambra, uguale per ogni impianto |
| Porto / terminal GNL | le rotte navali partono dal nulla |

Prima di `city_skyline`, `ai_datacenter` e `tank` serve una piccola estensione del motore: applicare lo
stato (blackout, standby, colore di fazione) ai materiali del GLB. Senza, il
modello nuovo sarebbe più bello ma toglierebbe informazioni al giocatore.

## Versioni precedenti conservate

- `nuclear/nuclear_before.glb` — primo prototipo del nucleare.
- `gas/gas_before.glb` — capannone Kenney CC0 originale, mai caricato dal gioco.
- `wind/wind_before.glb` — KayKit CC0 originale, una sola turbina.
