# Guida Asset 3D da Blender (`.glb`) — GeoNexus 2026

**Italiano** · [English](en/BLENDER-ASSETS-GUIDE.md)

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

## Slot `.glb` supportati (22 modelli)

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
| `fighter.glb` | Caccia |
| `tank.glb` | Divisione Corazzata / Carro sui fronti di guerra |
| `soldier.glb` | Squadra di Fanteria Tattica accanto ai carri sui fronti di guerra |
| `cargo_ship.glb` | Nave Cargo / Portacontainer sulle rotte marittime |
| `missile.glb` | Missile Tattico Aria-Terra lanciato dai caccia sui fronti |
| `cruise_ship.glb` | Nave da Crociera oceanica |
| `tanker.glb` | Super-Petroliera / Metaniera GNL sulle rotte energetiche |
| `airliner.glb` | Aereo di linea sulle rotte lunghe |
| `drone.glb` | Drone d'attacco nei raid |
| `construction.glb` | Cantiere al posto di centrali e data center in costruzione |
| `port.glb` | Porto del giocatore, all'inizio della prima rotta navale |
| `globe.glb` | Mesh del Globo 3D (raggio `2.0`, UV equirettangolari): non segue la misura 1×1 |

Nomi con effetto in gioco: i materiali che iniziano per `Light` si spengono in
blackout e in standby; i nodi `rotor_*` girano attorno a Z locale.

---

## Regole di modellazione ed esportazione in Blender

Per far sì che i tuoi modelli appaiano subito nella giusta scala e orientazione sia sulla Mappa 2.5D che sul Globo 3D:

1. **Dimensione (Bounding Box):** fai rientrare il modello in un cubo di circa **`1.0 × 1.0 × 1.0` metri** (il gioco lo scala automaticamente in base allo zoom della mappa e del globo).
2. **Origine (`Origin`):** posiziona l'origine `(0, 0, 0)` al **centro della base a terra** (o alla linea di galleggiamento per le navi), così il modello poggia perfettamente sul terreno o sull'oceano senza affondare né fluttuare.
3. **Orientamento in Blender:**
   - **Alto:** asse `+Z` di Blender (l'esportatore glTF con `+Y Up` attivo lo converte automaticamente in `+Y` per Bevy).
   - **Prua / Fronte** (per navi, aerei, carri armati): punta verso **`+Y` di Blender**. L'esportatore glTF `+Y Up` mappa `(x, y, z) → (x, z, -y)`: `+Y` in Blender diventa **`-Z`** in glTF/Bevy, cioè il fronte di marcia del gioco (stessa convenzione dei modelli procedurali). Verificato su Blender 5.3.1 con export di prova (`-Y` finisce su `+Z`, quindi sarebbe invertito).
   - **Eccezione:** `tank`, `fighter`, `frigate`, `cruise_ship` e `soldier` sono esportati con il fronte su `+Z`. Un file con questi nomi in `models/` viene girato dal motore; per la versione nell'eseguibile ci pensa `native/tools/standardize_models.py`, che uniforma anche misura e colori (e include `cargo_ship`, già su `-Z`). Dopo un nuovo export, sostituisci `native/assets/authoring/<slot>/<slot>_before.glb` e rilancia lo script.
   - Le dimensioni sulla mappa stanno tutte in `map_size` (`native/src/world3d/mod.rs`).
   - Il materiale `IdPanel` prende il colore amico/nemico (carri, caccia, fanteria).
4. **Budget poligoni (per restare a 100+ FPS):**
   - Stile consigliato: miniature di sfondo **Low-Poly PBR tattico** (*War Room / Civilization / Victoria 3*), **`300 – 2.000` triangoli** per modello. I modelli "hero" smooth fatti in Blender (`tank`, `cargo_ship`, `cruise_ship`, `fighter`) usano invece loft a spline, bevel multi-segmento e shading liscio con ~**8.500–15.600 triangoli**, restando in budget per il rendering real-time.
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

---

## Standard di creazione scene e asset 3D realistici in Blender (Look-Dev & Pipeline)

Per qualsiasi script Python Blender, scena promozionale o asset 3D creato per GeoNexus 2026 si applica questa checklist in 8 punti:

1. **Struttura modulare & confronti**: separare veicolo/edificio/strada/luci in funzioni Python distinte, usare misure metriche reali (es. piano edificio ~3,5 m; auto ~4,5 m × 1,9 m) e mantenere una camera fissa di riferimento per valutare ogni modifica una alla volta.
2. **Geometry Nodes & modellazione curata**: ambienti modulari leggeri distribuiti come istanze con variazione di altezze/tinte/dettagli; per i veicoli curare carrozzeria continua, passaruota, bevel, fessure pannelli, fanali con profondità e cerchi; booleane con solutore **Manifold** un taglio alla volta; ispezione isolata (retro e tre quarti) prima dell'inserimento in scena.
3. **Materiali PBR (2K CC0 / Poly Haven)**: **Albedo/Base Color** in `sRGB`, **Roughness** e **Normal Map OpenGL (`nor_gl`)** in **`Non-Color`**, scala metrica reale con variazione lenta di tono anti-ripetizione; vernici metallizzate di tono medio leggibili anche in ombra con micro-graffi sui bordi.
4. **Practical Lighting**: nelle scene serali/notturne eliminare luci fittizie e illuminare solo tramite sorgenti visibili (lampioni con vetro separato dalla sorgente interna, finestre, fari) con decadimento fisico e zone d'ombra di stacco.
5. **Clearcoat Shading**: strato lucido trasparente su superfici bagnate/pozzanghere (~25% lisce con riflesso nitido, resto umido e ruvido) e clearcoat più leggero su carrozzerie, vetri e scafi navali.
6. **Volumetric Scattering**: foschia atmosferica leggera (densità ~`0,005`, anisotropia ~`0,5`, preservando i neri profondi), coni volumetrici locali sotto i faretti e denoiser attivo con campioni adeguati.
7. **Motion Blur**: otturatore `0,5` (o `0,25` su camere veloci), rotazione fisica coerente delle ruote e luci fanali leggermente esterne alla carrozzeria / invisibili a camera e vetro.
8. **Adattamento Cycles vs Motore Real-Time (Bevy 0.20)**:
   - **Blender (Cycles)**: fotorealismo per look-dev, render promozionali e cutscene.
   - **Bevy 0.20 (real-time in `native/`)**: esportare mesh pulite, UV e mappe PBR (`sRGB` albedo, `Non-Color` normal/roughness), mentre acqua animata (`shaders/water.wgsl`), fumo/esplosioni/nebbia volumetrica (`shaders/smoke.wgsl` + `vfx_smoke.rs`), clearcoat PBR (`world3d/models.rs`), bloom HDR (`camera.rs`), atmosfera Fresnel (`shaders/atmosphere.wgsl`) e nuvole invernali (`world3d/weather.rs`) girano nativamente sul motore real-time.
