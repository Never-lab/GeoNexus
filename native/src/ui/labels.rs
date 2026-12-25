use super::*;

/// Label mondo sul globo: painter puro (niente Area/widget), proiettate dal
/// centroide di ogni nazione candidata. Candidati: top 40 per PIL + giocatore
/// più selezionata/hoverata, deduplicati per iso. Culling emisfero
/// dot(normalize(punto), normalize(cam_pos)) > 0.12 e margine viewport 40px;
/// scartate anche le label sopra i rect della shell. Coordinate:
/// `Camera::world_to_viewport` (Bevy 0.20, verificato via docs.rs/Context7)
/// usa il rettangolo viewport con origine top-left (docs `Viewport`) e
/// l'esempio ufficiale mappa x->left, y->top degli UI node: stesso sistema
/// top-left/y-giù di egui, quindi conversione diretta a `egui::pos2`.
/// Font scalato allo zoom (globo: in draw_globe_labels; piatta: sotto).
/// Shared label candidates (globe + flat map): same set as before (top 40 by
/// GDP + player + selected/hovered, deduplicated by iso) but returned in
/// declutter priority order: player, selected, hovered first, then the top
/// 40 by gdp_b desc. Greedy declutter walks this order, so priority labels
/// always win their box over higher-GDP ones behind them.
pub(crate) fn label_candidates(
    economies: &Query<(&Nation, &mut NationEconomy)>,
    player: &str,
    selected: Option<&str>,
    hovered: Option<&str>,
) -> Vec<String> {
    let ranked: Vec<(String, f64)> = economies
        .iter()
        .map(|(nation, economy)| (nation.iso_num.clone(), economy.gdp_b))
        .collect();
    label_candidate_order(ranked, player, selected, hovered)
}

/// Pure ordering behind `label_candidates`: player, selected and hovered
/// first (priority labels), then the top 40 by GDP descending, deduplicated.
pub(crate) fn label_candidate_order(
    mut ranked: Vec<(String, f64)>,
    player: &str,
    selected: Option<&str>,
    hovered: Option<&str>,
) -> Vec<String> {
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut wanted: Vec<String> = Vec::new();
    let push = |iso: &str, wanted: &mut Vec<String>| {
        if !wanted.iter().any(|w| w == iso) {
            wanted.push(iso.to_string());
        }
    };
    push(player, &mut wanted);
    if let Some(iso) = selected {
        push(iso, &mut wanted);
    }
    if let Some(iso) = hovered {
        push(iso, &mut wanted);
    }
    for (iso, _) in ranked.iter().take(40) {
        push(iso, &mut wanted);
    }
    wanted
}

/// True for labels that must stay readable at any zoom (player, selected,
/// hovered), exempt from the close-zoom fade.
pub(crate) fn is_priority_label(
    iso: &str,
    player: &str,
    selected: Option<&str>,
    hovered: Option<&str>,
) -> bool {
    iso == player || selected == Some(iso) || hovered == Some(iso)
}

pub(crate) type LabelsByIso = std::collections::BTreeMap<String, (String, (f32, f32))>;

pub(crate) fn labels_by_iso(centroids: &Query<(&Nation, &NationCentroid)>) -> LabelsByIso {
    centroids
        .iter()
        .map(|(nation, centroid)| {
            (
                nation.iso_num.clone(),
                (nation.name.clone(), centroid.lat_lon),
            )
        })
        .collect()
}

/// Maximum number of accepted labels on the globe: tighter when zoomed out
/// (whole world visible) and looser when zoomed into a continent.
pub(crate) fn globe_label_budget(camera_distance: f32) -> usize {
    if camera_distance >= 5.5 {
        18
    } else if camera_distance >= 4.0 {
        24
    } else {
        32
    }
}

/// Shared viewport/shell gating: 40px margin inside the viewport rect and the
/// full estimated label box must stay on screen and clear of every shell rect
/// (not just its centre), so long names never sit under HUD/panels/dock.
pub(crate) fn label_box_visible(
    rect: &egui::Rect,
    block: &ShellPointerBlock,
    label_rect: &egui::Rect,
) -> bool {
    let inner = rect.shrink(40.0);
    if !inner.contains(label_rect.center()) || !rect.contains_rect(*label_rect) {
        return false;
    }
    ![
        block.hud,
        block.dock,
        block.panel,
        block.rail,
        block.inspector,
        block.ticker,
    ]
    .into_iter()
    .flatten()
    .any(|shell_rect| {
        let expanded = egui::Rect::from_min_max(
            egui::pos2(shell_rect.min.x - 4.0, shell_rect.min.y - 4.0),
            egui::pos2(shell_rect.max.x + 4.0, shell_rect.max.y + 4.0),
        );
        expanded.intersects(*label_rect)
    })
}

/// Estimated label box for decluttering: centred on the projected point,
/// width ~0.62 * font_size * chars (average glyph advance estimate, no text
/// layout pass), height = font_size.
pub(crate) const NATION_LABEL_PADDING: f32 = 2.0;
pub(crate) const PROVINCE_LABEL_PADDING: f32 = 10.0;
/// Flat-map ortho height below which admin-1 province labels are shown.
pub(crate) const PROVINCE_ZOOM_GATE: f32 = 120.0;
/// Only provinces with area (deg²) above this threshold are shown as major labels.
pub(crate) const MAJOR_PROVINCE_AREA_THRESHOLD: f64 = 5000.0;
/// Close-zoom fade of non-priority nation labels: full opacity at the
/// regional gate, fading linearly down to `NATION_LABEL_MIN_FADE` at max
/// zoom (height 40) so dense areas like Switzerland/Balkans do not become a
/// wall of text. Priority labels (player/selected/hovered) stay opaque.
pub(crate) const NATION_LABEL_FADE_START: f32 = 120.0;
pub(crate) const NATION_LABEL_FADE_END: f32 = 40.0;
pub(crate) const NATION_LABEL_MIN_FADE: f32 = 0.30;

pub(crate) fn province_labels_allowed(ortho_height: f32) -> bool {
    ortho_height < PROVINCE_ZOOM_GATE
}

/// Close-zoom fade of admin-1 province labels (#54): full opacity at the
/// regional gate, fading linearly to `PROVINCE_LABEL_MIN_FADE` at max zoom
/// (height 40). Without it province labels (base alpha 168) would outshine
/// the faded nation labels (min 0.30) and invert the label hierarchy exactly
/// where provinces overlap most.
pub(crate) const PROVINCE_LABEL_FADE_START: f32 = 120.0;
pub(crate) const PROVINCE_LABEL_FADE_END: f32 = 40.0;
pub(crate) const PROVINCE_LABEL_MIN_FADE: f32 = 0.45;

pub(crate) fn province_label_fade(ortho_height: f32) -> f32 {
    if !ortho_height.is_finite() || ortho_height >= PROVINCE_LABEL_FADE_START {
        return 1.0;
    }
    if ortho_height <= PROVINCE_LABEL_FADE_END {
        return PROVINCE_LABEL_MIN_FADE;
    }
    let t = (PROVINCE_LABEL_FADE_START - ortho_height)
        / (PROVINCE_LABEL_FADE_START - PROVINCE_LABEL_FADE_END);
    (1.0 + (PROVINCE_LABEL_MIN_FADE - 1.0) * t).clamp(PROVINCE_LABEL_MIN_FADE, 1.0)
}

pub(crate) fn province_label_font(nation_font_size: f32) -> f32 {
    (nation_font_size * 0.8).max(7.0)
}

pub(crate) fn nation_label_fade(ortho_height: f32, priority: bool) -> f32 {
    if priority || !ortho_height.is_finite() || ortho_height >= NATION_LABEL_FADE_START {
        return 1.0;
    }
    if ortho_height <= NATION_LABEL_FADE_END {
        return NATION_LABEL_MIN_FADE;
    }
    let t = (NATION_LABEL_FADE_START - ortho_height)
        / (NATION_LABEL_FADE_START - NATION_LABEL_FADE_END);
    (1.0 + (NATION_LABEL_MIN_FADE - 1.0) * t).clamp(NATION_LABEL_MIN_FADE, 1.0)
}

/// Estimated label box for decluttering: centred on the projected point,
/// width ~0.62 * font_size * chars (average glyph advance estimate, no text
/// layout pass), height = font_size.
pub(crate) fn label_box(pos: egui::Pos2, name: &str, font_size: f32) -> egui::Rect {
    let width = 0.62 * font_size * name.chars().count() as f32;
    egui::Rect::from_center_size(pos, egui::vec2(width, font_size))
}

/// Greedy declutter: accept the label only if its estimated box, inflated
/// by `padding`, intersects none of the already-accepted boxes. Provinces
/// pass a larger padding than nations.
pub(crate) fn label_box_accepted(
    accepted: &mut Vec<egui::Rect>,
    label_rect: egui::Rect,
    padding: f32,
) -> bool {
    let candidate = label_rect.expand(padding);
    if accepted.iter().any(|b| candidate.intersects(*b)) {
        return false;
    }
    accepted.push(label_rect);
    true
}

/// Flat-map font from the ortho height, reusing only the camera/transform
/// already read for projection (no new system parameter): px-per-world-unit
/// is measured as the viewport delta of a 1-unit vertical segment, so
/// ortho_height ~= viewport_rect height / px_per_unit (FixedVertical mode:
/// viewport_height is exactly the world height on screen).
/// size = clamp(2640 / ortho_height, 8, 15): 2640 = 11px at the default
/// MAP_HEIGHT 240 (camera.rs), so the default framing keeps font 11; cap 15
/// is reached below height 176 (regional zoom), floor 8 above 330 (max 340).
/// Any failed/degenerate projection falls back to the old fixed 11.
/// (font_size, ortho_height): ortho_height is the visible world height,
/// used as the zoom gate for regional labels (web HOI4 shows region names
/// only when zoomed in).
pub(crate) fn map_label_metrics(
    camera: &Camera,
    cam_transform: &GlobalTransform,
    rect: &egui::Rect,
) -> (f32, f32) {
    let (Ok(p0), Ok(p1)) = (
        camera.world_to_viewport(cam_transform, Vec3::new(0.0, 0.0, 0.01)),
        camera.world_to_viewport(cam_transform, Vec3::new(0.0, 1.0, 0.01)),
    ) else {
        return (11.0, f32::MAX);
    };
    let px_per_unit = (p1 - p0).length();
    if px_per_unit <= 0.0 || rect.height() <= 0.0 {
        return (11.0, f32::MAX);
    }
    let ortho_height = rect.height() / px_per_unit;
    ((2640.0 / ortho_height).clamp(8.0, 15.0), ortho_height)
}

/// Shared nation label paint: dark halo + 1px shadow, then TEXT_PRIMARY,
/// font scaled to the current zoom by the caller. `alpha` fades decluttered
/// non-priority labels at close zoom; 1.0 is full opacity.
pub(crate) fn paint_nation_label(
    painter: &egui::Painter,
    name: &str,
    pos: egui::Pos2,
    font_size: f32,
    alpha: f32,
) {
    let alpha = alpha.clamp(0.0, 1.0);
    let font = egui::FontId::proportional(font_size);
    let shadow = egui::Color32::from_black_alpha((155.0 * alpha).round() as u8);
    painter.text(
        pos + egui::vec2(1.0, 1.0),
        egui::Align2::CENTER_CENTER,
        name,
        font.clone(),
        shadow,
    );
    painter.text(
        pos + egui::vec2(-1.0, -1.0),
        egui::Align2::CENTER_CENTER,
        name,
        font.clone(),
        egui::Color32::from_black_alpha((90.0 * alpha).round() as u8),
    );
    let [r, g, b, _] = crate::theme::TEXT_PRIMARY.to_array();
    let color = egui::Color32::from_rgba_unmultiplied(r, g, b, (255.0 * alpha).round() as u8);
    painter.text(pos, egui::Align2::CENTER_CENTER, name, font, color);
}

/// Province labels: smaller font, attenuated colour and softer shadow so the
/// nation labels stay the visual hierarchy level above them. `alpha` is the
/// progressive close-zoom fade from `province_label_fade`.
pub(crate) fn paint_province_label(
    painter: &egui::Painter,
    name: &str,
    pos: egui::Pos2,
    font_size: f32,
    alpha: f32,
) {
    let alpha = alpha.clamp(0.0, 1.0);
    let font = egui::FontId::proportional(font_size);
    painter.text(
        pos + egui::vec2(1.0, 1.0),
        egui::Align2::CENTER_CENTER,
        name,
        font.clone(),
        egui::Color32::from_black_alpha((84.0 * alpha).round() as u8),
    );
    painter.text(
        pos + egui::vec2(-1.0, -1.0),
        egui::Align2::CENTER_CENTER,
        name,
        font.clone(),
        egui::Color32::from_black_alpha((90.0 * alpha).round() as u8),
    );
    painter.text(
        pos,
        egui::Align2::CENTER_CENTER,
        name,
        font,
        crate::theme::with_opacity(crate::theme::MAP_LABEL_PROVINCE, alpha),
    );
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_globe_labels(
    ctx: &egui::Context,
    centroids: &Query<(&Nation, &NationCentroid)>,
    economies: &Query<(&Nation, &mut NationEconomy)>,
    cameras: &Query<(&Camera, &GlobalTransform)>,
    player: &str,
    selected: Option<&str>,
    hovered: Option<&str>,
    block: &ShellPointerBlock,
) {
    let Some((camera, cam_transform)) = cameras.iter().next() else {
        return;
    };
    let cam_pos = cam_transform.translation();
    if cam_pos.length_squared() == 0.0 {
        return;
    }
    let cam_dir = cam_pos.normalize();
    // Globe font: size = clamp(66 / dist, 8, 15), dist = camera->origin.
    // 66 anchors the old fixed 11px at dist 6.0 (world framing/start in
    // camera.rs); cap 15 from dist <= 4.4 (focus/regional framing ~3.65),
    // floor 8 would need dist > 8.25 (past the 7.0 max, kept as a guard).
    let camera_distance = cam_pos.length();
    let font_size = (66.0 / camera_distance).clamp(8.0, 15.0);
    let budget = globe_label_budget(camera_distance);

    let wanted = label_candidates(economies, player, selected, hovered);
    let by_iso = labels_by_iso(centroids);
    let rect = ctx.viewport_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("globe-labels"),
    ));
    let mut accepted: Vec<egui::Rect> = Vec::new();
    let mut drawn = 0usize;
    for iso in &wanted {
        if drawn >= budget {
            break;
        }
        let Some((name, (lat, lon))) = by_iso.get(iso) else {
            continue;
        };
        let world = lat_lon_to_vec3(*lat, *lon, GLOBE_RADIUS + 0.02);
        if world.normalize_or_zero().dot(cam_dir) <= 0.16 {
            continue;
        }
        let Ok(viewport) = camera.world_to_viewport(cam_transform, world) else {
            continue;
        };
        let pos = egui::pos2(viewport.x, viewport.y);
        let label_rect = label_box(pos, name, font_size);
        if !label_box_visible(&rect, block, &label_rect) {
            continue;
        }
        if !label_box_accepted(&mut accepted, label_rect, NATION_LABEL_PADDING) {
            continue;
        }
        paint_nation_label(&painter, name, pos, font_size, 1.0);
        drawn += 1;
    }
}

/// Flat-map labels: same candidates/gating/style as the globe, no hemisphere
/// culling. World point through the Miller projection of map.rs
/// (`flat_project`: x=lon, y=miller(lat)), nations at z=0, borders at
/// z=0.005 (sea -0.02, graticule -0.01), so z=0.01 sits just above the
/// countries. Centroids come from the existing `NationCentroid` components
/// (globe entities carry them; map entities do not, and visibility does not
/// remove components). Same top-left `world_to_viewport` -> egui conversion
/// as globe. When zoomed in (ortho height < 120 world units), admin-1
/// region labels from `ProvinceLabels` are drawn too (web HOI4 parity).
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_map_labels(
    ctx: &egui::Context,
    centroids: &Query<(&Nation, &NationCentroid)>,
    economies: &Query<(&Nation, &mut NationEconomy)>,
    cameras: &Query<(&Camera, &GlobalTransform)>,
    player: &str,
    selected: Option<&str>,
    hovered: Option<&str>,
    block: &ShellPointerBlock,
    provinces: Option<&crate::map::ProvinceLabels>,
) {
    const MAP_LABEL_Z: f32 = 0.01;

    let Some((camera, cam_transform)) = cameras.iter().next() else {
        return;
    };
    let wanted = label_candidates(economies, player, selected, hovered);
    let by_iso = labels_by_iso(centroids);
    let rect = ctx.viewport_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("map-labels"),
    ));
    let (font_size, ortho_height) = map_label_metrics(camera, cam_transform, &rect);
    let mut accepted: Vec<egui::Rect> = Vec::new();
    for iso in &wanted {
        let Some((name, (lat, lon))) = by_iso.get(iso) else {
            continue;
        };
        let projected = crate::map::flat_project(*lon as f64, *lat as f64);
        let world = Vec3::new(projected.x, projected.y, MAP_LABEL_Z);
        let Ok(viewport) = camera.world_to_viewport(cam_transform, world) else {
            continue;
        };
        let pos = egui::pos2(viewport.x, viewport.y);
        let label_rect = label_box(pos, name, font_size);
        if !label_box_visible(&rect, block, &label_rect) {
            continue;
        }
        if !label_box_accepted(&mut accepted, label_rect, NATION_LABEL_PADDING) {
            continue;
        }
        let fade = nation_label_fade(
            ortho_height,
            is_priority_label(iso, player, selected, hovered),
        );
        paint_nation_label(&painter, name, pos, font_size, fade);
    }

    // Regional labels (admin-1), gated to regional zoom like the web map:
    // smaller font, attenuated colour and wider anti-collision padding;
    // never over accepted nation boxes nor outside viewport/shell.
    if !province_labels_allowed(ortho_height) {
        return;
    }
    let Some(provinces) = provinces else {
        return;
    };
    let region_font = province_label_font(font_size);
    let region_fade = province_label_fade(ortho_height);
    for (name, lat, lon, area) in &provinces.anchors {
        // Show only major provinces (above area threshold) to avoid crowding.
        if area < &MAJOR_PROVINCE_AREA_THRESHOLD {
            continue;
        }
        let projected = crate::map::flat_project(*lon as f64, *lat as f64);
        let world = Vec3::new(projected.x, projected.y, MAP_LABEL_Z);
        let Ok(viewport) = camera.world_to_viewport(cam_transform, world) else {
            continue;
        };
        let pos = egui::pos2(viewport.x, viewport.y);
        let raw = label_box(pos, name, region_font);
        let padded = raw.expand(PROVINCE_LABEL_PADDING);
        if !label_box_visible(&rect, block, &padded) {
            continue;
        }
        if !label_box_accepted(&mut accepted, raw, PROVINCE_LABEL_PADDING) {
            continue;
        }
        paint_province_label(&painter, name, pos, region_font, region_fade);
    }
}

/// Admin-1 hover outline on the flat map (web `WorldMapHOI4.tsx:2303-2327`):
/// dark outer stroke + brass stroke at zoom >= 2.2, visibility ramping in
/// from 0.65; concave fill is omitted (egui has no concave polygon fill).
pub(crate) fn draw_province_highlight(
    ctx: &egui::Context,
    camera: &Camera,
    cam_transform: &GlobalTransform,
    hovered_province: Option<&str>,
    index: Option<&crate::map::ProvinceIndex>,
) {
    let (Some(name), Some(index)) = (hovered_province, index) else {
        return;
    };
    let rect = ctx.viewport_rect();
    let (_, ortho_height) = map_label_metrics(camera, cam_transform, &rect);
    if !crate::picking::province_highlight_allowed(ortho_height, true, true, false) {
        return;
    }
    let Some(province) = index
        .provinces
        .iter()
        .find(|province| province.name == name)
    else {
        return;
    };
    let (y_min, y_max) = crate::map::flat_y_range();
    let zoom = (y_max - y_min) / ortho_height.max(1.0);
    let vis = (0.65 + ((zoom - 2.2) / 0.8) * 0.35).clamp(0.25, 1.0);
    let dark = egui::Color32::from_rgba_unmultiplied(20, 24, 30, (216.0 * vis) as u8);
    let gold = egui::Color32::from_rgba_unmultiplied(232, 206, 146, (242.0 * vis) as u8);
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("province-highlight"),
    ));
    for ring in &province.rings {
        let mut points = Vec::with_capacity(ring.len());
        for &(lon, lat) in ring {
            let projected = crate::map::flat_project(lon, lat);
            let Ok(viewport) =
                camera.world_to_viewport(cam_transform, Vec3::new(projected.x, projected.y, 0.006))
            else {
                continue;
            };
            points.push(egui::pos2(viewport.x, viewport.y));
        }
        if points.len() >= 3 {
            painter.add(egui::Shape::closed_line(
                points.clone(),
                egui::Stroke::new(2.4, dark),
            ));
            painter.add(egui::Shape::closed_line(
                points,
                egui::Stroke::new(1.35, gold),
            ));
        }
    }
}
