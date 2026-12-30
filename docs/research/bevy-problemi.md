# Registro dei problemi Bevy

Un difetto o un limite di Bevy che ha condizionato il gioco si annota qui (#111):
versione, caso minimo, cosa facciamo noi, segnalazione upstream. A ogni aggiornamento di
Bevy si ripassa la tabella, si toglie l'aggiramento che non serve più e si confrontano
le scene di `--bench` prima e dopo ([BUILD.md](../BUILD.md#banco-di-misura)).

Le segnalazioni collegate sono state lette il 2026-12-30. «Nessuna trovata» vuol dire che
la ricerca di quel giorno non ha dato un caso uguale, non che non esista: aprirne una
nuova spetta a Nicholas.

| # | Problema | Versione | Segnalazione upstream |
|---|---|---|---|
| 1 | Schermo intero esclusivo: superficie wgpu persa all'avvio | 0.20 / wgpu 30, Windows, AMD | [#13472](https://github.com/bevyengine/bevy/issues/13472), aperta |
| 2 | Negli shader `.wgsl` gli `#import` non esistono più | 0.20.1 | Scelta voluta, [#25088](https://github.com/bevyengine/bevy/pull/25088) |
| 3 | SSAO in proiezione ortografica: il raggio dipende dalla distanza della camera | 0.20.1 | [#13838](https://github.com/bevyengine/bevy/issues/13838), chiusa: riguardava un difetto più ampio |

## 1. Schermo intero esclusivo su AMD

- **Caso minimo:** finestra primaria creata con
  `WindowMode::Fullscreen(MonitorSelection::Primary, VideoModeSelection::Current)`.
- **Effetto:** «Parent device is lost» all'avvio. Osservato in precedenza nel progetto
  (nota in `settings.rs`), non riprodotto di nuovo per questo registro.
- **Aggiramento:** su Windows `window_mode_for` usa il bordo zero a tutto schermo.
- **Da ricontrollare:** togliere il ramo `cfg(target_os = "windows")` e avviare.

## 2. Niente `#import` nei `.wgsl`

- **Caso minimo (letto nel sorgente, non eseguito):**
  `#import bevy_pbr::forward_io::VertexOutput` in un file `.wgsl`. Il caricatore passa il testo a naga senza elaborarlo; gli import valgono solo per i `.wesl`
  (`bevy_shader-0.20.1/src/shader_cache.rs`, ramo `Source::Wgsl`).
- **Effetto:** `atmosphere.wgsl`, `smoke.wgsl` e `water.wgsl` ricopiano le strutture `View`
  e `VertexOutput` di Bevy. Se un aggiornamento le cambia, la copia resta indietro.
- **Aggiramento:** il test `custom_shaders_compile_in_the_real_renderer` crea le pipeline
  vere con i materiali del gioco e fallisce se uno shader non compila. Non si accorge di
  un campo spostato che mantiene tipo e dimensione: dopo un aggiornamento le strutture
  vanno riconfrontate a mano con `view.wesl` e `forward_io.wesl`.
- **Alternativa futura:** passare i tre file a `.wesl` e importare le strutture.

## 3. SSAO con camera ortografica

- **Caso minimo (ricavato dalla formula, non eseguito):** `ScreenSpaceAmbientOcclusion`
  su una camera ortografica, stessa scena, camera a 10 e poi a 90 unità: l'inquadratura
  non cambia, l'occlusione sì.
- **Causa letta nel sorgente:** `ssao.wesl:154` divide il raggio per `pixel_position.z`
  anche quando la proiezione non è prospettica.
- **Aggiramento:** `hdri.rs` moltiplica il raggio per `MAP_CAMERA_DIST` e per l'altezza
  visibile.
