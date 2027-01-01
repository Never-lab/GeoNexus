---
trigger: glob
globs: "native/src/assets/models/*, native/assets/authoring/**, native/tools/asset_*.py, native/src/world3d/**/*.rs, native/src/ships.rs, native/src/planes.rs, native/src/roads.rs, native/src/view.rs"
description: "Regole fisse per i modelli 3D nel motore: misure per categoria, limiti di peso, condivisione di mesh e materiali, distanze a cui si nascondono."
---

# Asset 3D e motore: regole fisse

Come si crea un modello è in `AGENTS.md` («Processo asset 3D») e in
[`native/assets/authoring/README.md`](../../native/assets/authoring/README.md). Qui c'è come
entra nel gioco. Per frame, memoria e misure vale [`performance.md`](performance.md).

## Misure

La grandezza la decide il gioco, non il file. Ogni `.glb` si misura una volta all'avvio
(`world3d/fit.rs`) e diventa lungo 1; poi conta solo `map_size` in `world3d/mod.rs`, in gradi di
mappa prima del fattore di zoom. Se questa tabella e il codice non coincidono, vale il codice.

| Categoria | `map_size` | Categoria | `map_size` |
|---|---:|---|---:|
| Capitale | 1,48 | Portaerei | 2,10 |
| Città | 1,16 | Fregata | 1,35 |
| Centrale, data center, cantiere | 1,00 | Caccia | 1,47 |
| Aeroporto | 0,90 | Drone | 1,80 |
| Nuova città | 0,84 | Missile | 0,72 |
| Paese | 0,68 | Carro | 1,08 |
| Villaggio | 0,56 | Soldato (altezza) | 0,345 |
| Nave civile | 0,96 | Porto | 0,55 |
| Peschereccio | 0,52 | Traliccio (altezza) | 0,11 |
| Aereo civile | 0,60 | Ponte | 0,17 |

Porto, traliccio e ponte non hanno fattore di zoom: sono legati a costa, cavi e fiume. Amico e
nemico hanno la stessa misura.

- **MUST** cambiare una grandezza solo in `map_size`. Mai un numero legato a un file.
- **MUST** usare `map_unit_scale` sulla mappa e `globe_unit_scale` sul globo.
- Eccezione ancora aperta: le navi da guerra sul globo hanno una misura propria (`military.rs`).

Per sostituire un modello segui «Sostituire un asset senza ricalibrare» nel README degli asset.

## Limiti

Ricavati dai 30 modelli inclusi, arrotondati sopra il più pesante di ogni gruppo. Li controlla il
test `every_model_stays_within_the_limits_of_its_kind`; una «parte» è un pezzo con un suo materiale.

| Gruppo | Triangoli | Parti | Texture | Peso |
|---|---:|---:|---:|---:|
| Siti: città, paesi, centrali, porto, aeroporto, cantiere | 4.000 | 16 | 44 | 2.500 KB |
| Navi | 2.000 | 9 | 27 | 1.100 KB |
| Aerei e droni | 1.000 | 6 | 19 | 650 KB |
| Carri, soldati, missili | 2.000 | 6 | 18 | 1.000 KB |
| Tralicci e ponti | 1.200 | 6 | 19 | 1.100 KB |

Texture PNG incorporate, lato massimo 512 px. Un limite si alza solo con un motivo scritto nella PR
e una misura prima/dopo: prima si prova a ridurre parti e texture.

## Un solo percorso

- **Caricamento:** tutti gli slot passano da `scan_blender_glb_overrides` e si attaccano con
  `attach_model`. Il globo carica la sola mesh in `globe.rs`.
- **Condivisione:** ogni copia usa le stesse mesh e gli stessi materiali. Per cambiare aspetto
  (blackout, amico/nemico) si sostituisce il materiale con uno condiviso. **MUST NOT** clonare un
  materiale per ogni copia.
- **Distanza:** ciò che da lontano è troppo piccolo ha una soglia unica per categoria, in gradi di
  visuale: pescherecci 24, villaggi 30, paesi 42, nuove città e aeroporti 56. Strade, ponti e
  tralicci hanno la loro in `roads.rs`. Un tipo nuovo usa `Visibility::Hidden`, non una scala quasi
  zero: rimpicciolito, l'oggetto si disegna lo stesso.
- **Scala:** chi sta fermo si riscala solo quando cambia lo zoom; chi si muove insieme alla posizione.
- **Vista nascosta:** niente di nuovo si anima nella vista che non è a schermo.

Il codice non rispetta ancora tutto: villaggi, paesi, aeroporti e pescherecci lontani sono solo
rimpiccioliti (`near_scale`), e pale, fumi, flotte e caccia si muovono anche nella vista nascosta.

## Montagne

Restano i rilievi del terreno (`terrain.rs`). Nessun modello 3D di montagna entra nel gioco.
