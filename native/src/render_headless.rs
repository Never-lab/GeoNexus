//! Test headless di rendering e grafica.
//!
//! Non richiedono GPU, display o nuove dipendenze: verificano che le
//! strutture di rendering (Nation, NationPaint, NationCentroid, colori,
//! mesh dei bordi, picking) siano coerenti, deterministiche e finiti.
//! L'eccezione è `shader_tests`, che avvia il renderer vero sull'adattatore
//! software di Windows (WARP) per compilare i tre WGSL.
//! Il rendering visivo completo (memoria, transizione Globo↔Mappa a schermo,
//! picking visivo) resta verificato manualmente (vedi docs/STATUS.md, sezione
//! "Limiti noti"); i tempi di frame si misurano con `--bench`.

#[cfg(test)]
mod tests {
    use bevy::math::Vec3;
    use bevy::prelude::Color;

    use crate::countries::{
        effective_color_iso, nation_color, nation_rgb, ribbon_mesh_from_segments, Nation,
        NationCentroid, NationPaint, NO_DATA_COLOR,
    };
    use crate::picking::nation_look;

    /// I componenti di rendering devono essere istanziabili con valori validi
    /// (nessun NaN, colori finiti).
    #[test]
    fn rendering_components_are_constructible() {
        let nation = Nation {
            iso_num: "380".into(),
            name: "Italia".into(),
        };
        assert_eq!(nation.iso_num, "380");
        assert_eq!(nation.name, "Italia");

        let paint = NationPaint {
            base: Color::srgb(0.5, 0.5, 0.5),
        };
        let s = paint.base.to_srgba();
        assert!(s.red.is_finite());
        assert!(s.green.is_finite());
        assert!(s.blue.is_finite());
        assert!(s.alpha.is_finite());

        let centroid = NationCentroid {
            lat_lon: (41.9, 12.5),
            lon_span: 10.0,
            lat_span: 8.0,
            major_span: 12.0,
            label_angle: 0.0,
        };
        assert!(centroid.lat_lon.0.is_finite());
        assert!(centroid.lat_lon.1.is_finite());
        assert!(centroid.lon_span.is_finite());
        assert!(centroid.lat_span.is_finite());
        assert!(centroid.major_span.is_finite());
        assert!(centroid.label_angle.is_finite());
    }

    /// I colori risolti per ISO devono essere deterministici e finiti.
    #[test]
    fn nation_colors_are_deterministic_and_finite() {
        for iso in [
            "380", "250", "276", "826", "156", "840", "643", "804", "792", "392",
        ] {
            let c1 = effective_color_iso(iso, iso);
            let c2 = effective_color_iso(iso, iso);
            assert_eq!(c1, c2, "colore non deterministico per ISO {iso}");
            let _rgb = nation_rgb(iso);
            let c = nation_color(iso);
            let s = c.to_srgba();
            assert!(
                s.red.is_finite()
                    && s.green.is_finite()
                    && s.blue.is_finite()
                    && s.alpha.is_finite(),
                "colore non finito per ISO {iso}"
            );
        }
    }

    /// Il colore di fallback NO_DATA deve essere finito.
    #[test]
    fn no_data_color_is_finite() {
        let c = Color::srgb(
            NO_DATA_COLOR[0] as f32 / 255.0,
            NO_DATA_COLOR[1] as f32 / 255.0,
            NO_DATA_COLOR[2] as f32 / 255.0,
        );
        let s = c.to_srgba();
        assert!(s.red.is_finite());
        assert!(s.green.is_finite());
        assert!(s.blue.is_finite());
        assert!(s.alpha.is_finite());
    }

    /// Il mesh dei bordi ribbon deve essere creato senza panic.
    #[test]
    fn ribbon_mesh_is_created_without_panic() {
        let segments = [
            (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)),
            (Vec3::new(0.0, 1.0, 0.0), Vec3::new(-1.0, 0.0, 0.0)),
            (Vec3::new(-1.0, 0.0, 0.0), Vec3::new(0.0, -1.0, 0.0)),
        ];
        let _mesh = ribbon_mesh_from_segments(&segments, 1.0, 0.01);
        // Se arriva qui, il mesh è stato creato senza panic.
    }

    /// `nation_look` non deve panic su tinte selezionate/hover.
    #[test]
    fn nation_look_does_not_panic_on_render_entities() {
        let base = Color::srgb(0.2, 0.3, 0.4);
        let _ = nation_look(base, true, false); // selected
        let _ = nation_look(base, false, true); // hovered
        let _ = nation_look(base, false, false); // normale
        let _ = nation_look(base, true, true); // selected + hovered
    }

    /// Regressione: i colori nazioni devono restare deterministici nel tempo
    /// (nessuna dipendenza da stato globale o orologio).
    #[test]
    fn nation_color_determinism_regression() {
        let iso = "380";
        let c1 = nation_color(iso);
        let c2 = nation_color(iso);
        assert_eq!(c1, c2);
        let s = c1.to_srgba();
        assert!(s.red.is_finite());
        assert!(s.green.is_finite());
        assert!(s.blue.is_finite());
        assert!(s.alpha.is_finite());
    }
}

/// The three custom shaders go through the pipelines the game builds: a WGSL
/// error, or a layout that no longer matches Bevy's, fails here.
#[cfg(all(test, windows))]
mod shader_tests {
    use std::time::{Duration, Instant};

    use bevy::app::PluginsState;
    use bevy::audio::AudioPlugin;
    use bevy::camera::{Hdr, RenderTarget};
    use bevy::prelude::*;
    use bevy::render::pipelined_rendering::PipelinedRenderingPlugin;
    use bevy::render::render_resource::{
        CachedPipelineState, PipelineCache, PipelineDescriptor, TextureFormat,
    };
    use bevy::render::settings::{Backends, WgpuSettings};
    use bevy::render::{RenderApp, RenderPlugin};
    use bevy::window::ExitCondition;
    use bevy::winit::WinitPlugin;

    use crate::globe::AtmosphereMaterial;
    use crate::vfx_smoke::{VolumetricSmokeMaterial, VolumetricVfxUniform};
    use crate::water::{make_ocean_material, OceanWaterMaterial};

    const SHADERS: [&str; 3] = ["atmosphere", "smoke", "water"];

    fn spawn_scene(
        mut commands: Commands,
        mut images: ResMut<Assets<Image>>,
        mut meshes: ResMut<Assets<Mesh>>,
        mut atmosphere: ResMut<Assets<AtmosphereMaterial>>,
        mut smoke: ResMut<Assets<VolumetricSmokeMaterial>>,
        mut water: ResMut<Assets<OceanWaterMaterial>>,
    ) {
        let target = images.add(Image::new_target_texture(
            64,
            64,
            TextureFormat::Rgba8UnormSrgb,
            None,
        ));
        commands.spawn((
            Camera3d::default(),
            Hdr,
            Msaa::Off,
            RenderTarget::Image(target.into()),
            Transform::from_xyz(0.0, 0.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
        ));
        let sphere = meshes.add(Sphere::new(1.0));
        commands.spawn((
            Mesh3d(sphere.clone()),
            MeshMaterial3d(atmosphere.add(AtmosphereMaterial {
                color: LinearRgba::WHITE,
            })),
        ));
        commands.spawn((
            Mesh3d(sphere.clone()),
            MeshMaterial3d(smoke.add(VolumetricSmokeMaterial {
                vfx: VolumetricVfxUniform {
                    params0: Vec4::ONE,
                    params1: Vec4::ONE,
                    tint_lit: Vec4::ONE,
                    tint_shadow: Vec4::ONE,
                },
                smoke_tex: Handle::default(),
            })),
        ));
        commands.spawn((
            Mesh3d(sphere),
            MeshMaterial3d(water.add(make_ocean_material(
                Handle::default(),
                Handle::default(),
                Handle::default(),
                true,
                false,
            ))),
        ));
    }

    /// Shaders whose pipeline is ready; panics on the first one that failed.
    fn compiled(app: &App) -> Vec<&'static str> {
        let shaders = app.world().resource::<Assets<Shader>>();
        let cache = app.sub_app(RenderApp).world().resource::<PipelineCache>();
        let mut ready = Vec::new();
        for pipeline in cache.pipelines() {
            let PipelineDescriptor::RenderPipelineDescriptor(descriptor) = &pipeline.descriptor
            else {
                continue;
            };
            let Some(shader) = descriptor
                .fragment
                .as_ref()
                .and_then(|fragment| shaders.get(&fragment.shader))
            else {
                continue;
            };
            let Some(name) = SHADERS
                .into_iter()
                .find(|name| shader.path.ends_with(&format!("shaders/{name}.wgsl")))
            else {
                continue;
            };
            match &pipeline.state {
                CachedPipelineState::Ok(_) => ready.push(name),
                CachedPipelineState::Err(error) => panic!("{name}.wgsl: {error}"),
                _ => {}
            }
        }
        ready.sort_unstable();
        ready.dedup();
        ready
    }

    #[test]
    fn custom_shaders_compile_in_the_real_renderer() {
        let mut app = App::new();
        app.add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: None,
                    exit_condition: ExitCondition::DontExit,
                    ..default()
                })
                .set(RenderPlugin {
                    render_creation: WgpuSettings {
                        backends: Some(Backends::DX12),
                        force_fallback_adapter: true,
                        ..default()
                    }
                    .into(),
                    synchronous_pipeline_compilation: true,
                    ..default()
                })
                .disable::<WinitPlugin>()
                .disable::<PipelinedRenderingPlugin>()
                .disable::<AudioPlugin>(),
        );
        bevy::asset::embedded_asset!(app, "shaders/atmosphere.wgsl");
        bevy::asset::embedded_asset!(app, "shaders/smoke.wgsl");
        bevy::asset::embedded_asset!(app, "shaders/water.wgsl");
        app.add_plugins((
            MaterialPlugin::<AtmosphereMaterial>::default(),
            MaterialPlugin::<VolumetricSmokeMaterial>::default(),
            MaterialPlugin::<OceanWaterMaterial>::default(),
        ))
        .add_systems(Startup, spawn_scene);
        while app.plugins_state() == PluginsState::Adding {
            bevy::tasks::tick_global_task_pools_on_main_thread();
        }
        app.finish();
        app.cleanup();

        let started = Instant::now();
        loop {
            app.update();
            let ready = compiled(&app);
            if ready == SHADERS {
                return;
            }
            assert!(
                started.elapsed() < Duration::from_secs(120),
                "only {ready:?} were compiled"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}
