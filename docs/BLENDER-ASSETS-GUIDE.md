# Guida Asset 3D da Blender (`.glb`) — GeoNexus 2026

GeoNexus carica automaticamente qualsiasi modello 3D esportato da **Blender** in formato **glTF Binary (`.glb`)** senza dover ricompilare il gioco né modificare codice Rust.

---

## Dove mettere i file `.glb`

Crea (se non esiste) la cartella **`models`** accanto all'eseguibile e inserisci lì i tuoi file:

- **Versione Desktop / Release (`.exe`):** `<cartella_dell_exe>/models/<nome>.glb`
  - Esempio sul tuo Desktop: `C:\Users\andre\Desktop\models\nuclear.glb`
  - Esempio nella cartella build: `native/target/release/models/nuclear.glb`
- **Versione Sviluppo (`cargo run`):** `native/models/<nome>.glb`

Al riavvio del gioco, il motore rileva i file presenti e sostituisce **1-a-1** il modello base procedurale sia sulla **Mappa 2.5D** sia sul **Globo 3D** (e disabilita automaticamente il picking sui figli per non bloccare i click sulle nazioni).

---

## Slot `.glb` supportati (13 modelli)

| Nome file in `models/` | Cosa sostituisce in gioco |
|---|---|
| `nuclear.glb` | Centrale Nucleare (torri di raffreddamento + reattore) |
| `wind.glb` | Parco Eolico |
| `solar.glb` | Parco Fotovoltaico |
| `gas.glb` | Centrale Gas / Terminal GNL |
| `hydro.glb` | Diga Idroelettrica |
| `coal.glb` | Centrale Carbone |
| `ai_datacenter.glb` | Super-Data Center AI Sovrano |
| `city_skyline.glb` | Skyline Urbano / Capitale |
| `carrier.glb` | Portaerei (Task Force sugli Stretti strategici) |
| `frigate.glb` | Fregata di Pattugliamento |
| `fighter.glb` | Caccia / Drone Tattico / Aereo di linea |
| `tank.glb` | Divisione Corazzata / Carro sui fronti di guerra |
| `cargo_ship.glb` | Nave Cargo / Petroliera sulle rotte marittime |

---

## Regole di modellazione ed esportazione in Blender

Per far sì che i tuoi modelli appaiano subito nella giusta scala e orientazione sia sulla Mappa 2.5D che sul Globo 3D:

1. **Dimensione (Bounding Box):** fai rientrare il modello in un cubo di circa **`1.0 × 1.0 × 1.0` metri** (il gioco lo scala automaticamente in base allo zoom della mappa e del globo).
2. **Origine (`Origin`):** posiziona l'origine `(0, 0, 0)` al **centro della base a terra** (o alla linea di galleggiamento per le navi), così il modello poggia perfettamente sul terreno o sull'oceano senza affondare né fluttuare.
3. **Orientamento in Blender:**
   - **Alto:** asse `+Z` di Blender (l'esportatore glTF con `+Y Up` attivo lo converte automaticamente in `+Y` per Bevy).
   - **Prua / Fronte** (per navi, aerei, carri armati): punta verso **`-Y` di Blender** (che in glTF diventa `-Z`, ovvero il fronte di marcia del gioco).
4. **Budget poligoni (per restare a 100+ FPS):**
   - Stile consigliato: **Low-Poly PBR tattico** (*War Room / Civilization / Victoria 3*), **`300 – 2.000` triangoli** per modello.
   - Usa materiali **Principled BSDF** (colore base, roughness, metallic, eventuale emissione per luci finestre/neon AI). Evita texture 4K su miniature piccole (`512×512` o solo colori PBR bastano e pesano pochi KB).
5. **Esportazione da Blender (`File → Export → glTF 2.0 (.glb/.gltf)`):**
   - Format: **`glTF Binary (.glb)`**
   - Transform: spunta **`+Y Up`**
   - Geometry: spunta **`Apply Modifiers`** e **`Normals`**
   - Material: **`Export`**
   - Salva con il nome esatto della tabella (es. `models/nuclear.glb`).

---

## Verifica rapida

Avvia il gioco: i file caricati vengono registrati nel log di avvio con:
`World3d: loaded Blender override models/<nome>.glb`
e sostituiscono subito la miniatura corrispondente in partita.
