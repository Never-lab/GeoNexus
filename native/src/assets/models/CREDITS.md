# Modelli 3D embedded

Tutti i modelli `.glb` in questa cartella sono auto-contenuti (nessuna URI esterna).

`nuclear`, `wind`, `hydro`, `gas`, `coal`, `solar`, `city_skyline`, `ai_datacenter`,
`carrier`, `airliner`, `drone`, `construction`, `port`, `globe`, `cargo_ship`, `tanker`,
`cruise_ship`, `frigate`, `tank`, `tank_enemy`, `fighter` e `fighter_enemy` sono **originali
GeoNexus** (CADCraft + Python + TextureCraft, sorgenti in `native/assets/authoring/`).

`soldier` è un **originale GeoNexus** modellato in Blender da andreimariocojocaru e portato allo
standard comune con `native/tools/standardize_models.py`. Il file di partenza è
`native/assets/authoring/soldier/soldier_before.glb`. Nella stessa struttura restano i suoi
`tank`, `fighter`, `frigate`, `cruise_ship` e `cargo_ship`, in gioco fino alla v1.11.0.

Ogni slot può comunque essere sovrascritto da un `.glb` utente in `models/<slot>.glb`
(vedi `docs/BLENDER-ASSETS-GUIDE.md`).
