# Blocco 4 — Inventario shell, salvataggi, audio e comandi (estratto audit read-only)

Nota: estratto dell'audit esplorativo del 2026-12-24; la tabella 1-1 definitiva è in
`docs/TRACK-MIGRAZIONE-NATIVA.md` (sezione Blocco 4).

## Conteggio concetti
5 requisiti, ~68 concetti (Menu Pausa 11, Salvataggi 11, Scorciatoie+provincia 12,
Impostazioni 17, Audio 17). Nativo attuale: ~60 mancanti, 4 parziali, nessun requisito completo.

## Gap principali
- Pausa assente: nessun `PauseMenuModal`/Esc/HUD Menu; `native/src/ui.rs:258-317` ha solo chip e velocità.
- Salvataggi: slot fisso `native/src/save.rs:225-250` (`saves/slot.json`), nessun meta/lista/eliminazione; UI `ui.rs:1804-1864, 2035-2060`.
- Tastiera: zero handler in nativo (solo mouse in `picking.rs:98-176`, `camera.rs:133-232`); mancano Spazio, 1-4, Esc, F11/Alt+Invio, WASD. Hover provincia assente: `ProvinceLabels` solo anchor (`map.rs:51-57,147-156,546-598`), `load_provinces` scarta `id`/`iso2`; tooltip nazione `ui.rs:819-957` senza provincia.
- Impostazioni: `src/engine/settings.ts` e `SettingsModal.tsx` non portati; nessun displayMode/quality/capDpr/reducedAnimations/showFps/volumi/persistenza; finestra fissa 1600x900 (`main.rs:55-62`).
- Audio: `src/engine/audio.ts` non portato; in `native/Cargo.lock` già presenti `bevy_audio 0.20.1`, `rodio 0.22.2`, `cpal 0.17.3`.

## Design senza nuove dipendenze
- `native/src/settings.rs` + JSON in `native/_userdata/settings.json` (stessi default/valori web); applica `WindowMode`, qualità/DPR via `scale_factor_override`/Fxaa, `showFps` come badge egui, `reducedAnimations` su navi/aerei/effetti.
- Multi-slot in `native/saves/<slot>.json` con wrapper `{version,slot,savedAt,meta}` e `sanitizeSlot`; migrare `slot.json`; modali egui Pause/Save/Settings.
- Audio: PCM WAV generato in memoria (accordo D minor 9 + LFO come `audio.ts:87-101`) via `AudioSource`/sink `bevy_audio`, bus music/sfx/master e mute; fallback senza device.
- Shortcut con `ButtonInput<KeyCode>`/input egui, guardia focus input e gate modali; hover provincia con griglia in `map.rs`, `NationFocus.hovered_province`, nome sotto nazione nel tooltip.

## WIP da preservare
`native/assets/admin1.json` è copia identica di `src/data/admin1.json` (SHA256 uguale);
non rompere `map.rs:1257-1270`, `ui.rs:798-816` (label regioni zoom `ortho<120`),
`camera.rs:35-36`, `picking.rs:41-49`; aggiornare `ShellPointerBlock` per i nuovi modali.

## File di riferimento
Web: `src/App.tsx`, `src/components/{PauseMenuModal,SaveLoadModal,SettingsModal,WorldMapHOI4,Globe3D,StartScreen}.tsx`,
`src/engine/{storage,settings,audio}.ts`, `src/data/provinceLoader.ts`, `electron/main.cjs`.
Nativo: `native/src/{ui,save,map,game,picking,camera,theme,main}.rs`, `native/Cargo.toml`.
