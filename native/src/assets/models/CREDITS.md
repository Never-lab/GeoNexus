# Modelli 3D embedded

Tutti i modelli `.glb` in questa cartella sono auto-contenuti (nessuna URI esterna).

`nuclear`, `wind`, `hydro`, `gas`, `coal`, `solar`, `city_skyline`, `ai_datacenter`,
`carrier`, `airliner`, `drone`, `construction`, `port` e `globe` sono **originali
GeoNexus** (CADCraft + Python + TextureCraft, sorgenti in `native/assets/authoring/`).

`tank`, `fighter`, `frigate`, `cruise_ship`, `cargo_ship` e `soldier` sono **originali GeoNexus**
modellati in Blender da andreimariocojocaru e portati allo standard comune con
`native/tools/standardize_models.py`. I file di partenza sono
`native/assets/authoring/<slot>/<slot>_before.glb`.

La nave cargo (`ship_cargo_a.glb`) è già accreditata in `../ships/CREDITS.md`.
Ogni slot può comunque essere sovrascritto da un `.glb` utente in `models/<slot>.glb`
(vedi `docs/BLENDER-ASSETS-GUIDE.md`).
