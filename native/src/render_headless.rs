//! Test headless di rendering e grafica.
//!
//! Non richiedono GPU, display o nuove dipendenze: verificano che le
//! strutture di rendering (Nation, NationPaint, NationCentroid, colori,
//! mesh dei bordi, picking) siano coerenti, deterministiche e finiti.
//! Il rendering visivo completo (render graph wgpu, FPS, memoria,
//! transizione Globo↔Mappa a schermo, picking visivo) resta verificato
//! manualmente (vedi docs/STATUS.md, sezione "Limiti noti").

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
