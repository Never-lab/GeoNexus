# 3D assets from Blender (`.glb`)

[Italiano](../BLENDER-ASSETS-GUIDE.md) · **English**

GeoNexus loads any 3D model exported from **Blender** as **glTF Binary (`.glb`)**, with no
rebuild and no Rust changes.

This guide is about replacing models on your own machine. Models that ship with the game
follow the mandatory process in
[native/assets/authoring/README.md](../../native/assets/authoring/README.md) (Italian).

## Where to put the files

Create a **`models`** folder if it does not exist:

- **Release (`.exe`):** `<exe_folder>/models/<name>.glb`
- **Development (`cargo run`):** `native/models/<name>.glb`

On the next start the engine finds the files and replaces each matching model, one for
one, on both the **2.5D map** and the **3D globe**. Picking is disabled on the model's
parts, so they never block clicks on nations.

## Supported slots (22 models)

| File in `models/` | What it replaces |
|---|---|
| `nuclear.glb` | Nuclear plant (cooling towers and reactor) |
| `wind.glb` | Wind farm |
| `solar.glb` | Solar farm |
| `gas.glb` | Gas plant / LNG terminal |
| `hydro.glb` | Hydroelectric dam |
| `coal.glb` | Coal plant |
| `ai_datacenter.glb` | Sovereign AI data centre |
| `city_skyline.glb` | City or capital skyline |
| `carrier.glb` | Aircraft carrier (task forces in the strategic straits) |
| `frigate.glb` | Patrol frigate |
| `fighter.glb` | Fighter jet |
| `tank.glb` | Tank / armoured division on war fronts |
| `soldier.glb` | Infantry squad next to the tanks |
| `cargo_ship.glb` | Container ship on sea routes |
| `missile.glb` | Air-to-ground missile fired by fighters |
| `cruise_ship.glb` | Ocean cruise ship |
| `tanker.glb` | Oil or LNG tanker on energy routes |
| `airliner.glb` | Airliner on long routes |
| `drone.glb` | Attack drone in raids |
| `construction.glb` | Building site shown for plants and data centres under construction |
| `port.glb` | The player's port, at the start of the first sea route |
| `globe.glb` | 3D globe mesh (radius `2.0`, equirectangular UVs): exempt from the 1×1 size rule |

Names with an effect in the game: materials starting with `Light` switch off in blackout
and standby; `rotor_*` nodes spin around their local Z axis.

## Modelling and export rules

1. **Size:** fit the model in a cube of about **`1.0 × 1.0 × 1.0` metres**. The game scales
   it with the map and globe zoom.
2. **Origin:** put `(0, 0, 0)` at the **centre of the base on the ground**, or on the
   waterline for ships, so the model neither sinks nor floats.
3. **Orientation in Blender:**
   - **Up:** Blender `+Z`. The glTF exporter with `+Y Up` converts it to Bevy's `+Y`.
   - **Front** of ships, aircraft and tanks: Blender **`+Y`**. The exporter maps
     `(x, y, z) → (x, z, -y)`, so Blender `+Y` becomes **`-Z`** in glTF/Bevy, the game's
     forward direction. Checked with a test export on Blender 5.3.1.
   - **Exception:** `tank`, `fighter`, `frigate`, `cruise_ship` and `soldier` are exported
     facing `+Z`. The engine turns files with these names found in `models/`; for the
     version in the executable, `native/tools/standardize_models.py` does it and also
     evens out size and colours (it covers `cargo_ship` too, already on `-Z`). After a new
     export, replace `native/assets/authoring/<slot>/<slot>_before.glb` and rerun the
     script.
   - Map sizes all live in `map_size` (`native/src/world3d/mod.rs`).
   - The `IdPanel` material takes the friend/foe colour (tanks, fighters, infantry).
4. **Polygon budget:**
   - Recommended: tactical low-poly PBR miniatures with **300–2,000 triangles** per model.
     The smooth hero models made in Blender (`tank`, `cargo_ship`, `cruise_ship`,
     `fighter`) use about 8,500–15,600.
   - Use **Principled BSDF** materials (base colour, roughness, metallic, optional
     emission for windows and neon). Avoid 4K textures on small miniatures: `512×512` or
     plain PBR colours are enough.
5. **Export (`File → Export → glTF 2.0`):**
   - Format: **`glTF Binary (.glb)`**
   - Transform: tick **`+Y Up`**
   - Geometry: tick **`Apply Modifiers`** and **`Normals`**
   - Material: **`Export`**
   - Save with the exact name from the table, for example `models/nuclear.glb`.

## Quick check

Start the game. Each loaded file appears in the startup log as
`World3d: loaded Blender override models/<name>.glb` and replaces its miniature at once.

## Standard for realistic Blender scenes and assets

This checklist applies to every Blender Python script, promotional scene or 3D asset made
for GeoNexus:

1. **Modular structure and comparisons:** separate Python functions for vehicle, building,
   road and lights; real metric sizes (building floor ~3.5 m, car ~4.5 × 1.9 m); one fixed
   reference camera, one change at a time.
2. **Geometry Nodes and careful modelling:** light modular environments as instances with
   varied heights, tints and details. For vehicles, look after continuous bodywork, wheel
   arches, bevels, panel gaps, headlight depth and rims. Booleans with the **Manifold**
   solver, one cut at a time; inspect the model alone, back and three-quarter view, before
   placing it.
3. **PBR materials (2K CC0 / Poly Haven):** base colour in `sRGB`; roughness and OpenGL
   normal map (`nor_gl`) in `Non-Color`; real metric scale with slow tone variation
   against tiling; mid-tone metallic paints that read in shadow, with fine edge scratches.
4. **Practical lighting:** in evening and night scenes light only from visible sources
   (street lamps with glass separate from the inner source, windows, headlights), with
   physical falloff and dark areas for separation.
5. **Clearcoat:** glossy layer on wet surfaces and puddles (~25% smooth with a sharp
   reflection, the rest damp and rough); lighter on bodywork, glass and hulls.
6. **Volumetric scattering:** light haze (density ~`0.005`, anisotropy ~`0.5`, deep blacks
   preserved), local cones under spotlights, denoiser on with enough samples.
7. **Motion blur:** shutter `0.5`, or `0.25` for fast cameras; physically consistent wheel
   rotation; headlight sources slightly outside the bodywork and invisible to camera and
   glass.
8. **Cycles versus the real-time engine (Bevy 0.20):**
   - **Blender (Cycles):** look-dev, promotional renders and cutscenes.
   - **Bevy (`native/`):** export clean meshes, UVs and PBR maps. Animated water
     (`shaders/water.wgsl`), smoke, explosions and fog (`shaders/smoke.wgsl` +
     `vfx_smoke.rs`), clearcoat (`world3d/models.rs`), HDR bloom (`camera.rs`), the
     atmosphere (`shaders/atmosphere.wgsl`) and winter clouds (`world3d/weather.rs`) run
     in the engine.
