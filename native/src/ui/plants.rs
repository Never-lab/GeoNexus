//! 2D vector power-plant badges (Map + Globe) and interactive Geopolitical-style
//! map/globe site placement mode (Issue #69).

use std::f32::consts::TAU;

use super::*;
use crate::countries::{lat_lon_to_vec3, CountryLandIndex};
use crate::economy::PlantKind;
use crate::globe::{PlantMarkerInfo, PlayerPlant, PlayerPlants, GLOBE_RADIUS};
use crate::picking::cursor_world_to_lon_lat;
use crate::world3d::infra::separate_sites;

#[derive(Resource, Default, Clone, Debug)]
pub struct PlantPlacementState {
    pub pending_kind: Option<&'static str>,
    pub selected_region: Option<String>,
    /// Plant whose decommission waits for the player's confirmation (#208).
    pub(crate) pending_decommission: Option<PendingDecommission>,
    /// Coast found for the last cursor position: searched again when it moves.
    port_hover: Option<PortHover>,
}

/// Cursor position and the port site next to it.
type PortHover = ((f32, f32), Option<(f32, f32)>);

/// Exact inverse of `countries::lat_lon_to_vec3` for points on the sphere.
pub(crate) fn vec3_to_lat_lon(point: Vec3) -> Option<(f32, f32)> {
    let len = point.length();
    if !len.is_finite() || len <= 1e-6 {
        return None;
    }
    let dir = point / len;
    let lat = dir.y.clamp(-1.0, 1.0).asin().to_degrees();
    let lon = (-dir.z).atan2(dir.x).to_degrees();
    if lat.is_finite() && lon.is_finite() {
        Some((lat, lon))
    } else {
        None
    }
}

/// Intersect a camera viewport ray with the globe sphere of radius `GLOBE_RADIUS`
/// and return `(lat, lon)` of the front-most hit point.
pub(crate) fn globe_cursor_to_lat_lon(
    camera: &Camera,
    cam_transform: &GlobalTransform,
    cursor: Vec2,
) -> Option<(f32, f32)> {
    let ray = camera.viewport_to_world(cam_transform, cursor).ok()?;
    let oc = ray.origin;
    let d = *ray.direction;
    let b = oc.dot(d);
    let c = oc.length_squared() - GLOBE_RADIUS * GLOBE_RADIUS;
    let disc = b * b - c;
    if disc < 0.0 {
        return None;
    }
    let sqrt_d = disc.sqrt();
    let t = if -b - sqrt_d > 0.0 {
        -b - sqrt_d
    } else if -b + sqrt_d > 0.0 {
        -b + sqrt_d
    } else {
        return None;
    };
    let hit = oc + d * t;
    vec3_to_lat_lon(hit)
}

/// Convert the current screen pointer to `(lat, lon)` on whichever view is active.
pub(crate) fn pointer_to_lat_lon(
    view: MapView,
    camera: &Camera,
    cam_transform: &GlobalTransform,
    pointer: egui::Pos2,
) -> Option<(f32, f32)> {
    let cursor = Vec2::new(pointer.x, pointer.y);
    match view {
        MapView::Map => {
            let world = crate::camera::map_cursor_to_world(camera, cam_transform, cursor)?;
            let (lon, lat) = cursor_world_to_lon_lat(world)?;
            Some((lat as f32, lon as f32))
        }
        MapView::Globe => globe_cursor_to_lat_lon(camera, cam_transform, cursor),
    }
}

fn kind_from_key(key: &str) -> Option<PlantKind> {
    match key {
        "solar" => Some(PlantKind::Solar),
        "wind" => Some(PlantKind::Wind),
        "gas" => Some(PlantKind::Gas),
        "hydro" => Some(PlantKind::Hydro),
        "coal" => Some(PlantKind::Coal),
        "nuclear" => Some(PlantKind::Nuclear),
        _ => None,
    }
}

fn plant_color32(kind: PlantKind) -> egui::Color32 {
    let c = kind.marker_color().to_srgba();
    egui::Color32::from_rgb(
        (c.red * 255.0).round().clamp(0.0, 255.0) as u8,
        (c.green * 255.0).round().clamp(0.0, 255.0) as u8,
        (c.blue * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

/// Paints a crisp, compact 2D circular badge with a distinct energy-type vector
/// emblem inside (replaces oversized 3D cylinders cleanly on both map & globe).
pub(crate) fn paint_plant_badge(
    painter: &egui::Painter,
    center: egui::Pos2,
    radius: f32,
    kind: PlantKind,
    under_construction: bool,
    hovered: bool,
) {
    let r = if hovered { radius * 1.22 } else { radius };
    let accent = plant_color32(kind);
    if under_construction {
        painter.circle_stroke(center, r + 2.5, egui::Stroke::new(1.3, theme::ACCENT_AMBER));
    }
    painter.circle_filled(
        center,
        r + 1.0,
        egui::Color32::from_rgba_unmultiplied(10, 14, 19, 235),
    );
    painter.circle_filled(
        center,
        r - 0.5,
        egui::Color32::from_rgba_unmultiplied(20, 26, 34, 240),
    );
    painter.circle_stroke(
        center,
        r,
        egui::Stroke::new(if hovered { 1.8 } else { 1.3 }, accent),
    );
    let s = r * 0.56;
    let stroke = egui::Stroke::new(1.25, accent);
    match kind {
        PlantKind::Solar => {
            painter.circle_filled(center, s * 0.45, accent);
            for i in 0..8 {
                let a = TAU * (i as f32 / 8.0);
                let dir = egui::vec2(a.cos(), a.sin());
                painter.line_segment(
                    [center + dir * (s * 0.65), center + dir * (s * 1.08)],
                    egui::Stroke::new(1.1, accent),
                );
            }
        }
        PlantKind::Wind => {
            let hub = center + egui::vec2(0.0, -s * 0.25);
            painter.line_segment(
                [hub, center + egui::vec2(0.0, s * 0.95)],
                egui::Stroke::new(1.2, accent),
            );
            for i in 0..3 {
                let a = -std::f32::consts::FRAC_PI_2 + TAU * (i as f32 / 3.0);
                let tip = hub + egui::vec2(a.cos(), a.sin()) * (s * 0.82);
                painter.line_segment([hub, tip], stroke);
            }
            painter.circle_filled(hub, 1.4, accent);
        }
        PlantKind::Hydro => {
            // Water droplet
            painter.add(egui::Shape::convex_polygon(
                vec![
                    center + egui::vec2(0.0, -s * 0.95),
                    center + egui::vec2(s * 0.68, s * 0.15),
                    center + egui::vec2(0.0, s * 0.90),
                    center + egui::vec2(-s * 0.68, s * 0.15),
                ],
                accent,
                egui::Stroke::NONE,
            ));
        }
        PlantKind::Nuclear => {
            // Stylized atom/trefoil emblem
            painter.circle_filled(center, s * 0.26, accent);
            for i in 0..3 {
                let a = -std::f32::consts::FRAC_PI_2 + TAU * (i as f32 / 3.0);
                let c = center + egui::vec2(a.cos(), a.sin()) * (s * 0.62);
                painter.circle_filled(c, s * 0.28, accent);
            }
        }
        PlantKind::Gas => {
            // Stylized flame
            painter.add(egui::Shape::convex_polygon(
                vec![
                    center + egui::vec2(0.0, -s * 0.95),
                    center + egui::vec2(s * 0.65, s * 0.25),
                    center + egui::vec2(0.0, s * 0.92),
                    center + egui::vec2(-s * 0.65, s * 0.25),
                ],
                accent,
                egui::Stroke::NONE,
            ));
            painter.circle_filled(
                center + egui::vec2(0.0, s * 0.22),
                s * 0.28,
                egui::Color32::from_rgb(255, 242, 198),
            );
        }
        PlantKind::Coal => {
            // Factory base + chimney
            painter.rect_filled(
                egui::Rect::from_min_max(
                    center + egui::vec2(-s * 0.78, -s * 0.05),
                    center + egui::vec2(s * 0.78, s * 0.78),
                ),
                1.0,
                accent,
            );
            painter.rect_filled(
                egui::Rect::from_min_max(
                    center + egui::vec2(-s * 0.55, -s * 0.85),
                    center + egui::vec2(-s * 0.15, -s * 0.05),
                ),
                0.5,
                accent,
            );
            painter.rect_filled(
                egui::Rect::from_min_max(
                    center + egui::vec2(s * 0.12, -s * 0.68),
                    center + egui::vec2(s * 0.48, -s * 0.05),
                ),
                0.5,
                accent,
            );
        }
    }
}

/// Direct click target resolved from interactive 3D miniatures & map overlays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum LivingMapClick {
    Chokepoint,
    AiDataCenter,
    WarFront,
}

/// True while a badge anchored at `world` is on the near side of the globe.
/// The horizon depends on the camera distance, so it is measured at the badge.
fn globe_badge_visible(world: Vec3, cam_pos: Vec3) -> bool {
    globe_surface_facing(world, cam_pos) > 0.08
}

/// Draws crisp 2D energy-plant badges for the player and selected nation on the
/// 2D flat map (and when zoomed in on the 3D globe), aligned with 3D miniature
/// Groups nearby screen-space plant markers so distant/world zoom stays readable (#141).
pub(crate) fn cluster_plant_markers(
    points: &[(usize, egui::Pos2)],
    min_dist: f32,
) -> Vec<Vec<usize>> {
    let mut clusters: Vec<(egui::Pos2, Vec<usize>)> = Vec::new();
    for &(idx, pos) in points {
        if let Some((center, members)) = clusters
            .iter_mut()
            .find(|(c, _)| c.distance(pos) <= min_dist)
        {
            let n = members.len() as f32;
            *center = egui::pos2(
                (center.x * n + pos.x) / (n + 1.0),
                (center.y * n + pos.y) / (n + 1.0),
            );
            members.push(idx);
        } else {
            clusters.push((pos, vec![idx]));
        }
    }
    clusters.into_iter().map(|(_, members)| members).collect()
}

/// positions so clicking any 3D power plant opens Energia directly.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_plant_badges_overlay(
    player_iso: &str,
    ctx: &egui::Context,
    view: MapView,
    visible: bool,
    cameras: &Query<(&Camera, &GlobalTransform)>,
    economies: &Query<(&Nation, &mut NationEconomy)>,
    selected_iso: Option<&str>,
    player_plants: &PlayerPlants,
    block: &ShellPointerBlock,
) -> (Option<PlantMarkerInfo>, Option<Option<String>>) {
    if !visible || block.modal_open {
        return (None, None);
    }
    let Some((camera, cam_transform)) = cameras.iter().next() else {
        return (None, None);
    };
    let rect = ctx.viewport_rect();
    let pointer = ctx.input(|i| i.pointer.hover_pos());
    let clicked_frame = ctx.input(|i| i.pointer.primary_clicked());
    let cam_pos = cam_transform.translation();
    let radius = match view {
        MapView::Map => 8.5,
        MapView::Globe => 7.5,
    };

    // Only render energy badges/hitboxes for the player's own nation (never foreign nations').
    let wanted_isos: [&str; 1] = [player_iso];
    let _ = selected_iso;

    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        egui::Id::new("plant-badges"),
    ));
    let mut hovered_info: Option<PlantMarkerInfo> = None;
    let mut clicked_plant_region: Option<Option<String>> = None;

    for iso in wanted_isos {
        let Some((nation, economy)) = economies.iter().find(|(n, _)| n.iso_num == iso) else {
            continue;
        };
        for shown in &player_plants.shown {
            let plant = shown.plant;
            let world = match view {
                MapView::Map => shown.on_map,
                MapView::Globe => {
                    if !globe_badge_visible(shown.on_globe, cam_pos) {
                        continue;
                    }
                    shown.on_globe
                }
            };
            let Ok(vp) = camera.world_to_viewport(cam_transform, world) else {
                continue;
            };
            let pos = egui::pos2(vp.x, vp.y);
            if !rect.contains(pos) {
                continue;
            }
            let badge_rect =
                egui::Rect::from_center_size(pos, egui::vec2(radius * 2.0, radius * 2.0));
            if [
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
                egui::Rect::from_min_max(
                    egui::pos2(shell_rect.min.x, shell_rect.min.y),
                    egui::pos2(shell_rect.max.x, shell_rect.max.y),
                )
                .intersects(badge_rect)
            }) {
                continue;
            }
            let close_3d_map = view == MapView::Map && cam_pos.z < 89.2;
            if close_3d_map {
                let hit_r = radius + 9.0;
                let is_hovered = pointer.is_some_and(|p| p.distance(pos) <= hit_r);
                if is_hovered {
                    let accent = plant_color32(plant.kind);
                    painter.circle_stroke(pos, radius + 4.0, egui::Stroke::new(2.0, accent));
                    hovered_info = Some(PlantMarkerInfo::from_plant(
                        &nation.iso_num,
                        &nation.name,
                        economy.population_m,
                        plant,
                    ));
                    if clicked_frame && iso == player_iso {
                        clicked_plant_region = Some(None);
                    }
                }
            }
        }
        // Cluster overlapping badges when zoomed out so icons do not bury Italy (#141).
        let close_3d_map = view == MapView::Map && cam_pos.z < 89.2;
        if !close_3d_map {
            let mut projected: Vec<(usize, egui::Pos2)> = Vec::new();
            for (idx, shown) in player_plants.shown.iter().enumerate() {
                let world = match view {
                    MapView::Map => shown.on_map,
                    MapView::Globe => {
                        if !globe_badge_visible(shown.on_globe, cam_pos) {
                            continue;
                        }
                        shown.on_globe
                    }
                };
                let Ok(vp) = camera.world_to_viewport(cam_transform, world) else {
                    continue;
                };
                let pos = egui::pos2(vp.x, vp.y);
                if !rect.contains(pos) {
                    continue;
                }
                let badge_rect =
                    egui::Rect::from_center_size(pos, egui::vec2(radius * 2.0, radius * 2.0));
                if overlaps_shell(block, &badge_rect) {
                    continue;
                }
                projected.push((idx, pos));
            }
            for members in cluster_plant_markers(&projected, 22.0) {
                if members.len() == 1 {
                    let idx = members[0];
                    let shown = &player_plants.shown[idx];
                    let (_, pos) = projected.iter().find(|(i, _)| *i == idx).copied().unwrap();
                    let is_hovered = pointer.is_some_and(|p| p.distance(pos) <= radius + 4.5);
                    paint_plant_badge(
                        &painter,
                        pos,
                        radius,
                        shown.plant.kind,
                        shown.plant.build_days_left > 0,
                        is_hovered,
                    );
                    if is_hovered {
                        hovered_info = Some(PlantMarkerInfo::from_plant(
                            &nation.iso_num,
                            &nation.name,
                            economy.population_m,
                            shown.plant,
                        ));
                        if clicked_frame && iso == player_iso {
                            clicked_plant_region = Some(None);
                        }
                    }
                } else {
                    let mut sum = egui::Vec2::ZERO;
                    for &m in &members {
                        if let Some((_, p)) = projected.iter().find(|(i, _)| *i == m) {
                            sum += p.to_vec2();
                        }
                    }
                    let center = (sum / members.len() as f32).to_pos2();
                    let cr = radius + 2.5;
                    let is_hovered = pointer.is_some_and(|p| p.distance(center) <= cr + 4.0);
                    painter.circle(
                        center,
                        cr,
                        egui::Color32::from_rgba_unmultiplied(24, 30, 42, 238),
                        egui::Stroke::new(if is_hovered { 2.0 } else { 1.3 }, theme::ACCENT_BRASS),
                    );
                    painter.text(
                        center,
                        egui::Align2::CENTER_CENTER,
                        format!("×{}", members.len()),
                        theme::font_ui_bold(ctx, 11.0),
                        theme::TEXT_PRIMARY,
                    );
                    if is_hovered {
                        if let Some(first) = members.first().map(|&m| &player_plants.shown[m]) {
                            hovered_info = Some(PlantMarkerInfo::from_plant(
                                &nation.iso_num,
                                &nation.name,
                                economy.population_m,
                                first.plant,
                            ));
                        }
                        if clicked_frame && iso == player_iso {
                            clicked_plant_region = Some(None);
                        }
                    }
                }
            }
        }
    }
    (hovered_info, clicked_plant_region)
}

/// Picks a free, strictly on-land `(lat, lon)` near `(base_lat, base_lon)` so
/// repeated clicks on a regional energy-slot pill (e.g. `Lombardia 1/8`, `2/8`,
/// ...) never collide with `NationEconomy::plant_at` (`TOL = 0.01°`) and never
/// fail on narrow/coastal regions whose visual anchor sits near water.
pub(crate) fn resolve_free_region_site(
    economy: &NationEconomy,
    iso: &str,
    base_lat: f32,
    base_lon: f32,
    land_index: Option<&CountryLandIndex>,
) -> Option<(f32, f32)> {
    let is_valid_free = |lat: f32, lon: f32| -> bool {
        if !lat.is_finite() || !lon.is_finite() || !(-85.0..=85.0).contains(&lat) {
            return false;
        }
        if economy.plant_at(lat, lon).is_some() {
            return false;
        }
        land_index.is_none_or(|idx| idx.contains_point(iso, f64::from(lon), f64::from(lat)))
    };

    if is_valid_free(base_lat, base_lon) {
        return Some((base_lat, base_lon));
    }

    let cos_lat = base_lat.to_radians().cos().abs().max(0.25);
    const RADII_DEG: [f32; 8] = [0.04, 0.08, 0.14, 0.22, 0.34, 0.50, 0.72, 1.05];
    const ANGLES: usize = 12;
    for (ring_idx, &r) in RADII_DEG.iter().enumerate() {
        let phase = (ring_idx as f32) * 0.41;
        for step in 0..ANGLES {
            let theta = phase + TAU * (step as f32 / ANGLES as f32);
            let c_lat = (base_lat + r * theta.sin()).clamp(-84.5, 84.5);
            let mut c_lon = base_lon + (r * theta.cos()) / cos_lat;
            if c_lon > 180.0 {
                c_lon -= 360.0;
            } else if c_lon < -180.0 {
                c_lon += 360.0;
            }
            if is_valid_free(c_lat, c_lon) {
                return Some((c_lat, c_lon));
            }
        }
    }

    if let Some(idx) = land_index {
        for (c_lat, c_lon) in idx.sample_land_sites(iso, base_lat, base_lon, 16) {
            if is_valid_free(c_lat, c_lon) {
                return Some((c_lat, c_lon));
            }
        }
    }
    None
}

/// River point inside the region called `region`, the closest to its label.
fn hydro_region_site(
    economy: &NationEconomy,
    iso: &str,
    region: &str,
    (lat, lon): (f32, f32),
    land_index: Option<&CountryLandIndex>,
    provinces: &crate::map::ProvinceIndex,
) -> Option<(f32, f32)> {
    crate::rivers::nearest_river(lat, lon, crate::rivers::HYDRO_SEARCH_KM, |la, lo| {
        let (x, y) = (f64::from(lo), f64::from(la));
        land_index.is_none_or(|land| land.contains_point(iso, x, y))
            && crate::map::find_province_with_index(provinces, x, y)
                .is_some_and(|(_, province)| province.name.trim() == region)
            && economy.plant_at(la, lo).is_none()
    })
}

/// Banner of the placement mode: its rectangle, then whether the player asked
/// to cancel or to let the game choose.
fn placement_banner(
    ctx: &egui::Context,
    title: &str,
    line: &str,
    auto: bool,
) -> (egui::Rect, bool, bool) {
    let mut cancel = false;
    let mut auto_place = false;
    let area = egui::Area::new(egui::Id::new("plant-placement-banner"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_TOP, [0.0, 68.0])
        .show(ctx, |ui| {
            theme::popover_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(
                            egui::RichText::new(title)
                                .size(14.0)
                                .color(theme::TEXT_PRIMARY),
                        );
                        ui.label(
                            egui::RichText::new(line)
                                .size(12.0)
                                .color(theme::TEXT_SECONDARY),
                        );
                    });
                    if auto
                        && theme::button(
                            ui,
                            "Posizione automatica",
                            ButtonVariant::Secondary,
                            ButtonSize::Small,
                        )
                        .clicked()
                    {
                        auto_place = true;
                    }
                    if theme::button(ui, "Annulla", ButtonVariant::Ghost, ButtonSize::Small)
                        .clicked()
                    {
                        cancel = true;
                    }
                });
            });
        });
    (area.response.rect, cancel, auto_place)
}

fn over_placement_ui(pointer: egui::Pos2, banner: egui::Rect, block: &ShellPointerBlock) -> bool {
    let point = Vec2::new(pointer.x, pointer.y);
    banner.contains(pointer)
        || [
            block.hud,
            block.dock,
            block.panel,
            block.rail,
            block.inspector,
            block.ticker,
        ]
        .into_iter()
        .flatten()
        .any(|r| r.contains(point))
}

/// What a click would do, in a pill under the cursor.
fn placement_hint(
    ctx: &egui::Context,
    painter: &egui::Painter,
    pointer: egui::Pos2,
    text: String,
    color: egui::Color32,
) {
    let galley = painter.layout_no_wrap(text, theme::font_ui_bold(ctx, 12.0), color);
    let pill = egui::Rect::from_center_size(
        pointer + egui::vec2(0.0, 24.0),
        galley.size() + egui::vec2(14.0, 6.0),
    );
    painter.rect(
        pill,
        egui::CornerRadius::same(5),
        egui::Color32::from_rgba_unmultiplied(12, 16, 22, 238),
        egui::Stroke::new(1.2, color),
        egui::StrokeKind::Inside,
    );
    painter.galley(pill.center() - galley.size() * 0.5, galley, color);
}

fn owned_by_player(
    player_iso: &str,
    economies: &Query<(&Nation, &mut NationEconomy)>,
    land_index: Option<&CountryLandIndex>,
    lat: f32,
    lon: f32,
) -> bool {
    land_index.is_none_or(|idx| {
        idx.contains_point(player_iso, f64::from(lon), f64::from(lat))
            || economies.iter().any(|(_, e)| {
                e.annexed
                    && e.controller_iso == player_iso
                    && idx.contains_point(&e.iso_num, f64::from(lon), f64::from(lat))
            })
    })
}

/// Screen position of a point on the ground of either view.
fn site_to_screen(
    view: MapView,
    camera: &Camera,
    cam_transform: &GlobalTransform,
    (lat, lon): (f32, f32),
) -> Option<egui::Pos2> {
    let world = match view {
        MapView::Map => {
            let p = crate::map::flat_project(f64::from(lon), f64::from(lat));
            p.extend(crate::terrain::flat_surface_z_xy(p.x, p.y) + 0.04)
        }
        MapView::Globe => lat_lon_to_vec3(lat, lon, GLOBE_RADIUS + 0.02),
    };
    let site = camera.world_to_viewport(cam_transform, world).ok()?;
    Some(egui::pos2(site.x, site.y))
}

/// Site choice for a port or an airport (#242, #244), on both views. A port
/// goes to the coast closest to the cursor.
#[allow(clippy::too_many_arguments)]
fn draw_hub_placement_overlay(
    ctx: &egui::Context,
    view: MapView,
    cameras: &Query<(&Camera, &GlobalTransform)>,
    land: &CountryLandIndex,
    kind: HubKind,
    placement: &mut PlantPlacementState,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
    block: &ShellPointerBlock,
) {
    let player_iso = world.player.iso();
    let plan = kind.blueprint();
    let line = format!(
        "{} · cantiere {}g · {}",
        format_billions(plan.cost_b),
        plan.build_days,
        match kind {
            HubKind::Port => "clicca vicino alla costa",
            HubKind::Airport => "clicca sul territorio nazionale",
        }
    );
    let (banner, cancel, _) = placement_banner(ctx, kind.label_it(), &line, false);
    if cancel || ctx.input(|i| i.pointer.secondary_clicked()) {
        sfx.play(SfxKind::UiClick);
        placement.pending_kind = None;
        notice.message = "Posizionamento annullato.".into();
        return;
    }
    let (Some((camera, cam_transform)), Some(pointer)) =
        (cameras.iter().next(), ctx.input(|i| i.pointer.hover_pos()))
    else {
        return;
    };
    if block.modal_open || over_placement_ui(pointer, banner, block) {
        return;
    }
    let Some(pointed) = pointer_to_lat_lon(view, camera, cam_transform, pointer) else {
        return;
    };
    let owned = |lat: f32, lon: f32| owned_by_player(player_iso, economies, Some(land), lat, lon);
    let site = match kind {
        HubKind::Airport => Some(pointed),
        HubKind::Port => match placement.port_hover {
            Some((at, site)) if at == pointed => site,
            _ => {
                let site = crate::economy::port_site_near(pointed, owned, land);
                placement.port_hover = Some((pointed, site));
                site
            }
        },
    };
    let problem = match site {
        None => Some("Nessuna costa nazionale entro 120 km".to_string()),
        Some(site) => economies
            .iter()
            .find(|(nation, _)| nation.iso_num == player_iso)
            .and_then(|(_, economy)| {
                let owned = owned(site.0, site.1);
                crate::economy::hub_site_problem(economy, kind, site, owned, land)
            }),
    };

    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Tooltip,
        egui::Id::new("plant-placement-preview"),
    ));
    let color = if problem.is_none() {
        theme::ACCENT_EMERALD
    } else {
        theme::ACCENT_CRIMSON
    };
    let stroke = egui::Stroke::new(2.2, color);
    painter.circle_stroke(pointer, 16.0, stroke);
    let on_screen = site.and_then(|site| site_to_screen(view, camera, cam_transform, site));
    if let Some(at) = on_screen {
        if at.distance(pointer) > 16.0 {
            let edge = pointer + (at - pointer).normalized() * 16.0;
            painter.line_segment([edge, at], egui::Stroke::new(1.6, color));
        }
        painter.circle_filled(at, 4.5, color);
    }
    let hint = problem
        .clone()
        .unwrap_or_else(|| "Clicca per costruire qui".into());
    placement_hint(ctx, &painter, pointer, hint, color);

    if !ctx.input(|i| i.pointer.primary_clicked()) {
        return;
    }
    match (problem, site) {
        (None, Some(site)) => {
            sfx.play(SfxKind::UiClick);
            notice.message = run_hub(player_iso, &world.campaign, economies, kind, site, land);
            placement.pending_kind = None;
            overlay.drawer_open = true;
        }
        (problem, _) => {
            sfx.play(SfxKind::Alert);
            notice.message = problem.unwrap_or_default();
        }
    }
}

/// Interactive power-plant placement banner, live cursor land/water validator,
/// and click-to-build handler on both 2D map and 3D globe (#69).
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_plant_placement_overlay(
    ctx: &egui::Context,
    view: MapView,
    cameras: &Query<(&Camera, &GlobalTransform)>,
    land_index: Option<&CountryLandIndex>,
    province_index: Option<&crate::map::ProvinceIndex>,
    placement: &mut PlantPlacementState,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
    block: &ShellPointerBlock,
) {
    let player_iso = world.player.iso();
    let Some(kind_key) = placement.pending_kind else {
        return;
    };
    if let (Some(kind), Some(land)) = (HubKind::from_key(kind_key), land_index) {
        draw_hub_placement_overlay(
            ctx, view, cameras, land, kind, placement, world, economies, notice, overlay, sfx,
            block,
        );
        return;
    }
    let Some(kind) = kind_from_key(kind_key) else {
        placement.pending_kind = None;
        return;
    };
    let opt = PLANT_BUILD_OPTIONS.iter().find(|o| o.kind == kind_key);
    let title = opt.map_or(kind.label_it(), |o| o.name);
    let needs_river = kind == PlantKind::Hydro;
    let where_to_click = if needs_river {
        "clicca vicino a un fiume"
    } else {
        "clicca sul territorio nazionale"
    };
    let stats_line = opt
        .map(|o| {
            format!(
                "+{:.1} GW · {} · cantiere {}g",
                o.capacity_gw,
                format_billions(o.cost_b),
                o.build_days
            )
        })
        .unwrap_or_default();

    let (banner, cancel, auto_place) = placement_banner(
        ctx,
        title,
        &format!("{stats_line} · {where_to_click}"),
        true,
    );

    if cancel {
        sfx.play(SfxKind::UiClick);
        placement.pending_kind = None;
        notice.message = "Posizionamento centrale annullato.".into();
        return;
    }
    if auto_place {
        sfx.play(SfxKind::UiClick);
        placement.pending_kind = None;
        notice.message = run_plant(
            player_iso,
            &world.market,
            &world.wars,
            &world.diplomacy,
            &world.campaign,
            clock,
            economies,
            kind_key,
            land_index,
        );
        overlay.drawer_open = true;
        return;
    }

    // Right-click anywhere cancels placement mode.
    if ctx.input(|i| i.pointer.secondary_clicked()) {
        sfx.play(SfxKind::UiClick);
        placement.pending_kind = None;
        notice.message = "Posizionamento centrale annullato.".into();
        return;
    }

    let Some((camera, cam_transform)) = cameras.iter().next() else {
        return;
    };

    // Draw live regional energy-slot pills (e.g. "Lombardia  0/8") across ALL
    // regions of the player's nation right on the map/globe so the player sees
    // every region's capacity at a glance before clicking to build!
    let mut clicked_region_badge: Option<(String, u8, f32, f32)> = None;
    let pointer_opt = ctx.input(|i| i.pointer.hover_pos());
    let primary_clicked_frame = ctx.input(|i| i.pointer.primary_clicked());
    let over_ui_now = pointer_opt.is_some_and(|pointer| over_placement_ui(pointer, banner, block));
    if !block.modal_open {
        if let (Some(idx), Some(econ), Some(iso2)) = (
            province_index,
            player_nation(player_iso, economies),
            crate::cities::iso_num_to_iso2(player_iso),
        ) {
            let rect = ctx.viewport_rect();
            let cam_pos = cam_transform.translation();
            let reg_painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("plant-region-slots"),
            ));
            let mut seen_names = std::collections::HashSet::new();
            let mut placed_pills: Vec<egui::Rect> = Vec::new();
            let mut reg_items: Vec<(String, f32, f32, usize, u8)> = Vec::new();
            for prov in &idx.provinces {
                if !prov.iso2.eq_ignore_ascii_case(iso2) {
                    continue;
                }
                let trimmed = prov.name.trim();
                if trimmed.is_empty() || !seen_names.insert(trimmed.to_lowercase()) {
                    continue;
                }
                let (_, lat, lon, area) = crate::map::province_anchor(prov);
                let base = crate::economy::base_region_slots(trimmed, area);
                let max_s = econ.region_max_slots(trimmed, base);
                let used = econ.region_used_slots(trimmed);
                reg_items.push((trimmed.to_string(), lat, lon, used, max_s));
            }
            reg_items.sort_by(|a, b| b.4.cmp(&a.4).then_with(|| a.0.cmp(&b.0)));

            for (rname, lat, lon, used, max_s) in reg_items {
                let world = match view {
                    MapView::Map => {
                        let p = crate::map::flat_project(lon as f64, lat as f64);
                        Vec3::new(p.x, p.y, 0.015)
                    }
                    MapView::Globe => {
                        let w = lat_lon_to_vec3(lat, lon, GLOBE_RADIUS + 0.032);
                        if globe_surface_facing(w, cam_pos) <= 0.35 {
                            continue;
                        }
                        w
                    }
                };
                let Ok(vp) = camera.world_to_viewport(cam_transform, world) else {
                    continue;
                };
                let pos = egui::pos2(vp.x, vp.y);
                if !rect.contains(pos) {
                    continue;
                }
                let is_full = used >= max_s as usize;
                let pill_text = format!("{rname}  {used}/{max_s}");
                let accent = if is_full {
                    theme::ACCENT_CRIMSON
                } else {
                    theme::ACCENT_EMERALD
                };
                let galley = reg_painter.layout_no_wrap(
                    pill_text,
                    theme::font_ui_bold(ctx, 11.5),
                    if is_full {
                        theme::TEXT_DANGER
                    } else {
                        theme::TEXT_PRIMARY
                    },
                );
                let pill_rect =
                    egui::Rect::from_center_size(pos, galley.size() + egui::vec2(12.0, 6.0));
                if placed_pills
                    .iter()
                    .any(|r| r.expand(3.0).intersects(pill_rect))
                {
                    continue;
                }
                let hovered_pill =
                    !over_ui_now && pointer_opt.is_some_and(|p| pill_rect.contains(p));
                let border_color = if hovered_pill && !is_full {
                    theme::ACCENT_BRASS
                } else {
                    accent
                };
                let bg = if hovered_pill {
                    egui::Color32::from_rgba_unmultiplied(32, 44, 56, 245)
                } else {
                    egui::Color32::from_rgba_unmultiplied(14, 19, 26, 228)
                };
                reg_painter.rect(
                    pill_rect,
                    egui::CornerRadius::same(5),
                    bg,
                    egui::Stroke::new(if hovered_pill { 1.8 } else { 1.2 }, border_color),
                    egui::StrokeKind::Inside,
                );
                reg_painter.galley(
                    pill_rect.center() - galley.size() * 0.5,
                    galley,
                    theme::TEXT_PRIMARY,
                );
                placed_pills.push(pill_rect);
                if hovered_pill && primary_clicked_frame && !is_full {
                    clicked_region_badge = Some((rname, max_s, lat, lon));
                }
            }
        }
    }

    if let Some((reg_name, reg_max, lat, lon)) = clicked_region_badge {
        sfx.play(SfxKind::UiClick);
        placement.selected_region = Some(reg_name.clone());
        let resolved_coords = player_nation(player_iso, economies).and_then(|econ| {
            if needs_river {
                let anchor = (lat, lon);
                hydro_region_site(
                    &econ,
                    player_iso,
                    &reg_name,
                    anchor,
                    land_index,
                    province_index?,
                )
            } else {
                resolve_free_region_site(&econ, player_iso, lat, lon, land_index)
            }
        });
        if needs_river && resolved_coords.is_none() {
            notice.message =
                format!("{reg_name}: nessun fiume adatto a una diga, scegli un'altra regione.");
            return;
        }
        let (site_lat, site_lon) = match resolved_coords {
            Some((la, lo)) => (Some(la), Some(lo)),
            None => (None, None),
        };
        notice.message = run_plant_in_region(
            player_iso,
            &world.market,
            &world.wars,
            &world.diplomacy,
            &world.campaign,
            clock,
            economies,
            kind_key,
            Some(reg_name),
            Some(reg_max),
            site_lat,
            site_lon,
            land_index,
        );
        placement.pending_kind = None;
        overlay.drawer_open = true;
        return;
    }

    let Some(pointer) = pointer_opt else {
        return;
    };
    if over_ui_now || block.modal_open {
        return;
    }

    let on_own_land =
        |lat: f32, lon: f32| owned_by_player(player_iso, economies, land_index, lat, lon);
    let pointed = pointer_to_lat_lon(view, camera, cam_transform, pointer);
    let valid_land = pointed.is_some_and(|(lat, lon)| on_own_land(lat, lon));
    // A dam goes on the river next to the cursor, not under the cursor.
    let hit = if needs_river && valid_land {
        let player = economies
            .iter()
            .find(|(nation, _)| nation.iso_num == player_iso)
            .map(|(_, economy)| economy);
        pointed.and_then(|(lat, lon)| {
            crate::rivers::nearest_river(lat, lon, crate::rivers::HYDRO_RANGE_KM, |lat, lon| {
                on_own_land(lat, lon) && player.is_none_or(|p| p.plant_at(lat, lon).is_none())
            })
        })
    } else {
        pointed
    };
    let has_site = hit.is_some();

    // Resolve the real region under the cursor and its regional energy slot usage.
    let hovered_region: Option<(String, usize, u8)> =
        hit.filter(|_| valid_land).and_then(|(lat, lon)| {
            let idx = province_index?;
            let (_, prov) =
                crate::map::find_province_with_index(idx, f64::from(lon), f64::from(lat))?;
            let (_, _, _, area) = crate::map::province_anchor(prov);
            let base = crate::economy::base_region_slots(&prov.name, area);
            let econ = player_nation(player_iso, economies)?;
            let max_s = econ.region_max_slots(&prov.name, base);
            let used = econ.region_used_slots(&prov.name);
            Some((prov.name.clone(), used, max_s))
        });
    let region_has_slot = hovered_region
        .as_ref()
        .is_none_or(|(_, used, max_s)| *used < *max_s as usize);
    let can_place_here = valid_land && has_site && region_has_slot;

    // Live placement cursor preview + green/red status ring.
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Tooltip,
        egui::Id::new("plant-placement-preview"),
    ));
    let ring_color = if can_place_here {
        theme::ACCENT_EMERALD
    } else {
        theme::ACCENT_CRIMSON
    };
    painter.circle_stroke(pointer, 16.0, egui::Stroke::new(2.2, ring_color));
    if let (true, Some((lat, lon))) = (needs_river && valid_land, hit) {
        if let Some(site) = site_to_screen(view, camera, cam_transform, (lat, lon)) {
            let stroke = egui::Stroke::new(1.6, ring_color);
            if site.distance(pointer) > 16.0 {
                let edge = pointer + (site - pointer).normalized() * 16.0;
                painter.line_segment([edge, site], stroke);
            }
            painter.circle_filled(site, 4.5, ring_color);
        }
    }
    paint_plant_badge(&painter, pointer, 9.5, kind, false, true);
    let hint_text = if !valid_land {
        "Fuori dalla terraferma nazionale".to_string()
    } else if !has_site {
        format!("Nessun fiume entro {:.0} km", crate::rivers::HYDRO_RANGE_KM)
    } else if let Some((ref rname, used, max_s)) = hovered_region {
        if used >= max_s as usize {
            format!("{rname} PIENA ({used}/{max_s} slot)")
        } else {
            format!("{rname} ({used}/{max_s} slot) · Clicca per costruire")
        }
    } else {
        "Clicca per costruire qui".to_string()
    };
    placement_hint(ctx, &painter, pointer, hint_text, ring_color);

    // Primary click (short click without drag) confirms placement.
    let primary_clicked = ctx.input(|i| i.pointer.primary_clicked());
    if primary_clicked && pointed.is_some() {
        if let (true, Some((lat, lon))) = (can_place_here, hit) {
            sfx.play(SfxKind::UiClick);
            let (reg_name, reg_max) = match hovered_region {
                Some((r, _, max_s)) => (Some(r), Some(max_s)),
                None => (None, None),
            };
            if let Some(ref r) = reg_name {
                placement.selected_region = Some(r.clone());
            }
            notice.message = run_plant_in_region(
                player_iso,
                &world.market,
                &world.wars,
                &world.diplomacy,
                &world.campaign,
                clock,
                economies,
                kind_key,
                reg_name,
                reg_max,
                Some(lat),
                Some(lon),
                land_index,
            );
            placement.pending_kind = None;
            overlay.drawer_open = true;
        } else {
            sfx.play(SfxKind::Alert);
            notice.message = if !valid_land {
                "Sito non valido: scegli un punto sulla terraferma del tuo territorio nazionale."
                    .into()
            } else if !has_site {
                "Una centrale idroelettrica va costruita lungo un fiume: avvicinati a un corso d'acqua."
                        .into()
            } else {
                "Regione piena: scegli un'altra regione o espandi gli slot nel pannello Energia."
                    .into()
            };
        }
    }
}

/// From afar the badge of a front would cover whole countries around it: past
/// this many degrees of ground only a mark is drawn (#181).
pub(crate) fn front_badge_fits(width: f32, px_per_deg: f32) -> bool {
    const WIDEST_DEG: f32 = 10.0;
    width <= px_per_deg * WIDEST_DEG
}

/// Badge of a front: next to `anchor`, entirely on the side `lean` points to.
pub(crate) fn front_badge_rect(
    anchor: egui::Pos2,
    lean: egui::Vec2,
    size: egui::Vec2,
) -> egui::Rect {
    const GAP: f32 = 14.0;
    let half = size * 0.5 + egui::Vec2::splat(GAP);
    let reach = (half.x / lean.x.abs().max(1e-3)).min(half.y / lean.y.abs().max(1e-3));
    egui::Rect::from_center_size(anchor + lean * reach, size)
}

/// Living Tactical Map Overlay: projects Physical Energy/Gas Grid Conduits,
/// Progressive Provincial War Frontlines (`admin1.json`), Sanction Rings,
/// Global Strategic Chokepoints, Sovereign AI Data Centers, and Regional
/// Protests/Grid Stress onto both 2D Map & 3D Globe.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_nexus_map_overlay(
    player_iso: &str,
    ctx: &egui::Context,
    view: MapView,
    map_mode: MapMode,
    cameras: &Query<(&Camera, &GlobalTransform)>,
    nexus: &crate::nexus::NexusState,
    wars: &crate::war::ActiveWars,
    intel: &crate::intel::IntelState,
    economies: &Query<(&Nation, &mut NationEconomy)>,
    player: Option<&NationEconomy>,
    cities: Option<&crate::cities::WorldCities>,
    land_index: Option<&CountryLandIndex>,
    province_index: Option<&crate::map::ProvinceIndex>,
    fronts: &crate::world3d::front::WarFronts,
    player_plants: &PlayerPlants,
    block: &ShellPointerBlock,
) -> Option<LivingMapClick> {
    if block.modal_open {
        return None;
    }
    let (camera, cam_transform) = cameras.iter().next()?;
    let rect = ctx.viewport_rect();
    let cam_pos = cam_transform.translation();
    let pointer = ctx.input(|i| i.pointer.hover_pos());
    let clicked_frame = ctx.input(|i| i.pointer.primary_clicked());
    let now_t = ctx.input(|i| i.time) as f32;
    let pulse = (now_t * 3.4).sin() * 0.5 + 0.5;
    let over_shell = pointer.is_some_and(|p| {
        let pv = Vec2::new(p.x, p.y);
        [
            block.hud,
            block.dock,
            block.panel,
            block.rail,
            block.inspector,
            block.ticker,
        ]
        .into_iter()
        .flatten()
        .any(|r| r.contains(pv))
    });

    let project_geo = |lat: f32, lon: f32, r_offset: f32| -> Option<egui::Pos2> {
        let world = match view {
            MapView::Map => {
                let p = crate::map::flat_project(f64::from(lon), f64::from(lat));
                let gz = crate::terrain::flat_surface_z_xy(p.x, p.y);
                Vec3::new(p.x, p.y, gz + 0.04)
            }
            MapView::Globe => {
                let w = lat_lon_to_vec3(lat, lon, GLOBE_RADIUS + r_offset);
                if globe_surface_facing(w, cam_pos) <= 0.44 {
                    return None;
                }
                w
            }
        };
        let vp = camera.world_to_viewport(cam_transform, world).ok()?;
        let pos = egui::pos2(vp.x, vp.y);
        if !rect.shrink(16.0).contains(pos) {
            return None;
        }
        let pv = Vec2::new(pos.x, pos.y);
        if [
            block.hud,
            block.dock,
            block.panel,
            block.rail,
            block.inspector,
            block.ticker,
        ]
        .into_iter()
        .flatten()
        .any(|r| r.contains(pv))
        {
            return None;
        }
        Some(pos)
    };

    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::new("nexus-living-map"),
    ));
    let mut tooltip: Option<(egui::Pos2, String, egui::Color32)> = None;
    let mut clicked_target: Option<LivingMapClick> = None;

    // Player's plants, then data centers: same order as the 3D models.
    let plants = &player_plants.shown;
    let raw = plants.iter().map(PlayerPlant::site).chain(
        nexus
            .ai_datacenters
            .iter()
            .map(|dc| (dc.lat, dc.lon, false)),
    );
    let sites = if view == MapView::Map {
        separate_sites(player_iso, raw, cities, land_index)
    } else {
        raw.map(|(lat, lon, _)| (lat, lon)).collect()
    };
    let (plant_sites, ai_sites) = sites.split_at(plants.len());

    // 0A. Physical Power Grid Backbone & Energy Supply Corridors (visible on
    //     2.5D close-up or always in Energy map mode so infrastructure feels alive!).
    if let Some(econ) = player {
        let show_grid = map_mode == MapMode::Energia || (view == MapView::Map && cam_pos.z < 89.2);
        if show_grid {
            let cap_pos = cities
                .and_then(|wc| {
                    wc.cities
                        .iter()
                        .find(|c| c.iso_num == econ.iso_num && c.is_capital)
                        .map(|c| (c.lat, c.lon))
                })
                .unwrap_or((econ.lat as f32, econ.lon as f32));
            let grid_stressed = econ.energy_reserve_ratio < 0.96;
            let grid_color = if grid_stressed {
                egui::Color32::from_rgba_unmultiplied(214, 96, 86, 155)
            } else {
                egui::Color32::from_rgba_unmultiplied(200, 174, 116, 128)
            };
            if let Some(cap_screen) = project_geo(cap_pos.0, cap_pos.1, 0.024) {
                for (idx, PlayerPlant { plant, .. }) in plants.iter().enumerate() {
                    let (lat, lon) = plant_sites[idx];
                    let Some(p_screen) = project_geo(lat, lon, 0.024) else {
                        continue;
                    };
                    if p_screen.distance(cap_screen) < 12.0 {
                        continue;
                    }
                    let stroke_col = if plant.build_days_left > 0 {
                        egui::Color32::from_rgba_unmultiplied(201, 157, 80, 95)
                    } else {
                        grid_color
                    };
                    painter
                        .line_segment([p_screen, cap_screen], egui::Stroke::new(1.35, stroke_col));
                    if plant.build_days_left == 0 {
                        let flow = (now_t * 0.45 + idx as f32 * 0.23).fract();
                        let dot = p_screen.lerp(cap_screen, flow);
                        painter.circle_filled(
                            dot,
                            2.4,
                            if grid_stressed {
                                theme::ACCENT_CRIMSON
                            } else {
                                theme::ACCENT_BRASS
                            },
                        );
                    }
                }
                // High-density violet power feeds to active Sovereign AI Data Centers.
                for (idx, dc) in nexus.ai_datacenters.iter().enumerate() {
                    let (lat, lon) = ai_sites[idx];
                    let Some(dc_screen) = project_geo(lat, lon, 0.026) else {
                        continue;
                    };
                    let col = if dc.active && dc.build_days_left == 0 {
                        egui::Color32::from_rgba_unmultiplied(166, 126, 232, 165)
                    } else {
                        egui::Color32::from_rgba_unmultiplied(120, 130, 145, 90)
                    };
                    painter.line_segment([cap_screen, dc_screen], egui::Stroke::new(1.6, col));
                    if dc.active && dc.build_days_left == 0 {
                        let flow = (now_t * 0.72 + idx as f32 * 0.31).fract();
                        painter.circle_filled(
                            cap_screen.lerp(dc_screen, flow),
                            2.8,
                            theme::ACCENT_VIOLET,
                        );
                    }
                }
                // External energy supply pipelines / LNG corridors from partner nations.
                let chokepoint_crisis = nexus
                    .chokepoints
                    .iter()
                    .any(|c| c.status != crate::nexus::ChokepointStatus::Open);
                for (idx, partner_iso) in econ.partner_isos().iter().take(4).enumerate() {
                    let Some((_, partner)) =
                        economies.iter().find(|(n, _)| n.iso_num == *partner_iso)
                    else {
                        continue;
                    };
                    let Some(part_screen) =
                        project_geo(partner.lat as f32, partner.lon as f32, 0.024)
                    else {
                        continue;
                    };
                    let sanctioned = intel.sanctions_against(&econ.iso_num, partner_iso)
                        || intel.sanctions_against(partner_iso, &econ.iso_num);
                    let pipe_col = if sanctioned {
                        egui::Color32::from_rgba_unmultiplied(194, 93, 93, 150)
                    } else if chokepoint_crisis {
                        egui::Color32::from_rgba_unmultiplied(201, 157, 80, 125)
                    } else {
                        egui::Color32::from_rgba_unmultiplied(110, 168, 125, 115)
                    };
                    // Dashed pipeline segments so supply corridors read distinctly from borders.
                    let segs = 12;
                    for s in 0..segs {
                        if s % 2 == 1 {
                            continue;
                        }
                        let a = part_screen.lerp(cap_screen, s as f32 / segs as f32);
                        let b = part_screen.lerp(cap_screen, (s + 1) as f32 / segs as f32);
                        painter.line_segment([a, b], egui::Stroke::new(1.4, pipe_col));
                    }
                    if !sanctioned {
                        let flow = (now_t * 0.28 + idx as f32 * 0.27).fract();
                        painter.circle_filled(
                            part_screen.lerp(cap_screen, flow),
                            2.5,
                            if chokepoint_crisis {
                                theme::ACCENT_AMBER
                            } else {
                                theme::ACCENT_EMERALD
                            },
                        );
                    }
                }
            }
        }
    }

    // 0B. Clickable War Front badges riding directly on the real 3D moving
    //     contact line (actual progressive territorial coloring is rendered
    //     natively on map and globe by `sync_war_occupation_overlays` —
    //     zero flat 2D circles or misaligned province boxes!).
    let _ = province_index;
    for front in wars
        .fronts
        .iter()
        .filter(|w| w.phase == crate::war::WarPhase::Fighting)
    {
        let Some((_, att)) = economies.iter().find(|(n, _)| n.iso_num == front.attacker) else {
            continue;
        };
        let Some((_, def)) = economies.iter().find(|(n, _)| n.iso_num == front.defender) else {
            continue;
        };
        let Some(live) = fronts.get(&front.attacker, &front.defender) else {
            continue;
        };
        let Some((mid_lat, mid_lon)) = live.center else {
            continue;
        };
        if let Some(fpos) = project_geo(mid_lat, mid_lon, 0.018) {
            let pct = front.attacker_progress.abs().round() as i32;
            let status_txt = if front.attacker_progress.abs() < 1.5 {
                "Stallo".to_string()
            } else if front.attacker_progress > 0.0 {
                format!("{} +{pct}%", att.name)
            } else {
                format!("{} +{pct}%", def.name)
            };
            let place = if live.battle.is_some() {
                "SCONTRO NAVALE"
            } else {
                "FRONTE"
            };
            let tag = format!("{place} {} · {status_txt}", def.name.to_uppercase());
            let galley =
                painter.layout_no_wrap(tag, theme::font_ui_bold(ctx, 10.0), theme::TEXT_PRIMARY);
            // A degree and a half towards the middle of the larger country.
            let lon = (live.home.1 - mid_lon + 540.0).rem_euclid(360.0) - 180.0;
            let lean = Vec2::new(lon, live.home.0 - mid_lat).normalize_or(Vec2::Y) * 1.5;
            let aside = project_geo(mid_lat + lean.y, mid_lon + lean.x, 0.018);
            let size = galley.size() + egui::vec2(12.0, 5.0);
            // Hidden behind the edge of the globe: no room either.
            let px_per_deg = aside.map_or(0.0, |p| p.distance(fpos) / 1.5);
            let small = !front_badge_fits(size.x, px_per_deg);
            let pill_rect = if small {
                egui::Rect::from_center_size(fpos, egui::Vec2::splat(11.0))
            } else {
                let lean = aside.map_or(egui::vec2(0.0, -1.0), |p| (p - fpos).normalized());
                front_badge_rect(fpos, lean, size)
            };
            let badge_pos = pill_rect.center();
            // `project_geo` only clears the anchor: the pill sits beside it.
            if overlaps_shell(block, &pill_rect) {
                continue;
            }
            let hovered = !over_shell
                && pointer
                    .is_some_and(|p| pill_rect.expand(4.0).contains(p) || p.distance(fpos) <= 14.0);
            painter.line_segment(
                [fpos, pill_rect.clamp(fpos)],
                egui::Stroke::new(1.2, theme::ACCENT_CRIMSON),
            );
            painter.rect(
                pill_rect,
                egui::CornerRadius::same(if small { 5 } else { 4 }),
                egui::Color32::from_rgba_unmultiplied(32, 14, 16, 236),
                egui::Stroke::new(if hovered { 1.8 } else { 1.2 }, theme::ACCENT_CRIMSON),
                egui::StrokeKind::Inside,
            );
            if small {
                painter.circle_filled(fpos, 2.5, theme::ACCENT_CRIMSON);
            } else {
                painter.galley(
                    pill_rect.center() - galley.size() * 0.5,
                    galley,
                    theme::TEXT_PRIMARY,
                );
            }
            if hovered {
                tooltip = Some((
                    badge_pos,
                    format!(
                        "Fronte Attivo: {} vs {}\nSituazione: {}\nClicca per aprire il Comando Guerra",
                        att.name,
                        def.name,
                        status_txt
                    ),
                    theme::ACCENT_CRIMSON,
                ));
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                if clicked_frame {
                    clicked_target = Some(LivingMapClick::WarFront);
                }
            }
        }
    }

    // 0C. Sanction Containment Rings around nations currently under player sanctions.
    if let Some(econ) = player {
        for (nation, target_eco) in economies.iter() {
            if nation.iso_num == econ.iso_num {
                continue;
            }
            if intel.sanctions_against(&econ.iso_num, &nation.iso_num) {
                if let Some(spos) = project_geo(target_eco.lat as f32, target_eco.lon as f32, 0.030)
                {
                    let ring_r = 13.0 + pulse * 3.0;
                    painter.circle_stroke(
                        spos,
                        ring_r,
                        egui::Stroke::new(
                            1.3,
                            egui::Color32::from_rgba_unmultiplied(201, 157, 80, 155),
                        ),
                    );
                }
            }
        }
    }

    // 1. Global Strategic Chokepoints (Hormuz, Suez, Malacca, Taiwan, Baltic, Panama).
    for cp in &nexus.chokepoints {
        let (lat, lon) = cp.id.lat_lon();
        let Some(pos) = project_geo(lat, lon, 0.032) else {
            continue;
        };
        let (accent, radius) = match cp.status {
            crate::nexus::ChokepointStatus::Open => (theme::ACCENT_STEEL, 5.5),
            crate::nexus::ChokepointStatus::Tension => (theme::ACCENT_AMBER, 7.5),
            crate::nexus::ChokepointStatus::Blockaded => (theme::ACCENT_CRIMSON, 9.0),
        };
        let hovered = !over_shell && pointer.is_some_and(|p| p.distance(pos) <= radius + 9.0);
        if cp.status != crate::nexus::ChokepointStatus::Open {
            let halo_r = radius + 4.0 + pulse * 6.5;
            let halo_a = ((1.0 - pulse) * 145.0).round() as u8;
            painter.circle_stroke(
                pos,
                halo_r,
                egui::Stroke::new(
                    1.6,
                    egui::Color32::from_rgba_unmultiplied(
                        accent.r(),
                        accent.g(),
                        accent.b(),
                        halo_a,
                    ),
                ),
            );
        }
        let r = if hovered { radius * 1.22 } else { radius };
        painter.add(egui::Shape::convex_polygon(
            vec![
                egui::pos2(pos.x, pos.y - r),
                egui::pos2(pos.x + r, pos.y),
                egui::pos2(pos.x, pos.y + r),
                egui::pos2(pos.x - r, pos.y),
            ],
            egui::Color32::from_rgba_unmultiplied(12, 16, 22, 238),
            egui::Stroke::new(if hovered { 2.0 } else { 1.4 }, accent),
        ));
        painter.circle_filled(pos, (r * 0.36).max(2.0), accent);

        if cp.status != crate::nexus::ChokepointStatus::Open || hovered {
            let tag = if cp.status == crate::nexus::ChokepointStatus::Open {
                cp.id.short_label().to_string()
            } else {
                format!(
                    "{} · {}",
                    cp.id.short_label(),
                    cp.status.label_it().to_uppercase()
                )
            };
            let galley = painter.layout_no_wrap(tag, theme::font_ui_bold(ctx, 10.5), accent);
            let pill_center = pos + egui::vec2(0.0, -(r + 11.0));
            let pill_rect =
                egui::Rect::from_center_size(pill_center, galley.size() + egui::vec2(10.0, 4.0));
            painter.rect(
                pill_rect,
                egui::CornerRadius::same(4),
                egui::Color32::from_rgba_unmultiplied(12, 16, 22, 226),
                egui::Stroke::new(1.0, accent),
                egui::StrokeKind::Inside,
            );
            painter.galley(pill_rect.center() - galley.size() * 0.5, galley, accent);
        }

        if hovered {
            let days_note = if cp.days_left > 0 {
                format!(" · ancora {}g", cp.days_left)
            } else {
                String::new()
            };
            tooltip = Some((
                pos,
                format!(
                    "{} [{}]{days_note}\n{}\n{}\nClicca per gestire la Scorta Navale",
                    cp.id.name(),
                    cp.status.label_it(),
                    cp.id.strategic_role(),
                    cp.cause
                ),
                accent,
            ));
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            if clicked_frame {
                clicked_target = Some(LivingMapClick::Chokepoint);
            }
        }
    }

    // 2. Sovereign AI Super-Data Centers on player's regions (clickable -> Energia).
    for (dc, &(dc_lat, dc_lon)) in nexus.ai_datacenters.iter().zip(ai_sites) {
        let Some(pos) = project_geo(dc_lat, dc_lon, 0.030) else {
            continue;
        };
        let accent = if dc.build_days_left > 0 {
            theme::ACCENT_AMBER
        } else if dc.active {
            theme::ACCENT_VIOLET
        } else {
            theme::TEXT_MUTED
        };
        let hovered = !over_shell && pointer.is_some_and(|p| p.distance(pos) <= 15.0);
        let r = if hovered { 10.5 } else { 8.5 };
        let hex: Vec<egui::Pos2> = (0..6)
            .map(|i| {
                let a = TAU * (i as f32 / 6.0) - std::f32::consts::FRAC_PI_6;
                pos + egui::vec2(a.cos() * r, a.sin() * r)
            })
            .collect();
        painter.add(egui::Shape::convex_polygon(
            hex,
            egui::Color32::from_rgba_unmultiplied(16, 14, 28, 240),
            egui::Stroke::new(if hovered { 2.0 } else { 1.4 }, accent),
        ));
        painter.text(
            pos,
            egui::Align2::CENTER_CENTER,
            "AI",
            theme::font_ui_bold(ctx, 8.5),
            accent,
        );
        if hovered {
            let status = if dc.build_days_left > 0 {
                format!("In costruzione ({}g)", dc.build_days_left)
            } else if dc.active {
                format!("Operativo · Assorbe {:.1} GW", dc.power_gw)
            } else {
                "Standby (0 GW)".into()
            };
            tooltip = Some((
                pos,
                format!(
                    "Super-Data Center AI · {}\n{status}\nClicca per gestire in Energia",
                    dc.region
                ),
                accent,
            ));
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            if clicked_frame {
                clicked_target = Some(LivingMapClick::AiDataCenter);
            }
        }
    }

    // 3. Live Regional City Protests / Strikes & Grid Stress warnings across player hubs.
    if let Some(econ) = player {
        let strikes = econ.active_strikes();
        let angry_group = econ
            .social_groups
            .iter()
            .filter(|g| g.strike_risk > 62.0 || g.approval < 32.0)
            .max_by(|a, b| a.strike_risk.total_cmp(&b.strike_risk));
        let show_protest =
            !strikes.is_empty() || angry_group.is_some() || econ.stability_pct < 46.0;
        let show_grid_stress = econ.energy_reserve_ratio < 0.96;

        let mut player_hubs: Vec<(String, f32, f32, bool)> = cities
            .map(|wc| {
                wc.cities
                    .iter()
                    .filter(|c| c.iso_num == econ.iso_num)
                    .map(|c| (c.name.clone(), c.lat, c.lon, c.is_capital))
                    .collect()
            })
            .unwrap_or_default();
        player_hubs.sort_by_key(|(_, _, _, is_cap)| !*is_cap);
        if player_hubs.is_empty() {
            player_hubs.push((econ.name.clone(), econ.lat as f32, econ.lon as f32, true));
        }

        if show_protest {
            let hub_count = if !strikes.is_empty() { 3 } else { 2 };
            for (idx, (hub_name, hlat, hlon, is_cap)) in
                player_hubs.iter().take(hub_count).enumerate()
            {
                let Some(pos) = project_geo(*hlat, *hlon, 0.036) else {
                    continue;
                };
                let badge_pos = pos + egui::vec2(0.0, if *is_cap { -24.0 } else { -18.0 });
                let label = if let Some(first) = strikes.get(idx).or_else(|| strikes.first()) {
                    format!(
                        "SCIOPERO {} · {} ({}g)",
                        hub_name.to_uppercase(),
                        crate::economy::strike_sector_for(first).to_uppercase(),
                        first.days_left
                    )
                } else if let Some(g) = angry_group {
                    format!(
                        "PROTESTE {} · {}",
                        hub_name.to_uppercase(),
                        crate::economy::social_group_meta(g.id).name.to_uppercase()
                    )
                } else {
                    format!("TENSIONE · {}", hub_name.to_uppercase())
                };
                let color = if !strikes.is_empty() {
                    theme::ACCENT_CRIMSON
                } else {
                    theme::ACCENT_AMBER
                };
                let galley = painter.layout_no_wrap(label, theme::font_ui_bold(ctx, 10.0), color);
                let pill_rect =
                    egui::Rect::from_center_size(badge_pos, galley.size() + egui::vec2(12.0, 5.0));
                painter.rect(
                    pill_rect.expand(1.5 + pulse * 2.0),
                    egui::CornerRadius::same(6),
                    egui::Color32::TRANSPARENT,
                    egui::Stroke::new(
                        1.2,
                        egui::Color32::from_rgba_unmultiplied(
                            color.r(),
                            color.g(),
                            color.b(),
                            (130.0 * (1.0 - pulse)) as u8,
                        ),
                    ),
                    egui::StrokeKind::Outside,
                );
                painter.rect(
                    pill_rect,
                    egui::CornerRadius::same(4),
                    egui::Color32::from_rgba_unmultiplied(24, 14, 16, 238),
                    egui::Stroke::new(1.2, color),
                    egui::StrokeKind::Inside,
                );
                painter.galley(pill_rect.center() - galley.size() * 0.5, galley, color);
            }
        }

        if show_grid_stress {
            let cap_coords = &player_hubs[0];
            if let Some(pos) = project_geo(cap_coords.1, cap_coords.2, 0.036) {
                let badge_pos = pos + egui::vec2(0.0, 24.0);
                let pct = (econ.energy_reserve_ratio * 100.0).round();
                let color = if econ.energy_reserve_ratio < 0.94 {
                    theme::ACCENT_CRIMSON
                } else {
                    theme::ACCENT_AMBER
                };
                let label = format!("RETE SOTTO STRESS · {pct:.0}%");
                let galley = painter.layout_no_wrap(label, theme::font_ui_bold(ctx, 10.5), color);
                let pill_rect =
                    egui::Rect::from_center_size(badge_pos, galley.size() + egui::vec2(12.0, 5.0));
                painter.rect(
                    pill_rect,
                    egui::CornerRadius::same(4),
                    egui::Color32::from_rgba_unmultiplied(22, 16, 12, 238),
                    egui::Stroke::new(1.2, color),
                    egui::StrokeKind::Inside,
                );
                painter.galley(pill_rect.center() - galley.size() * 0.5, galley, color);
            }
        }
    }

    if let Some((anchor, text, accent)) = tooltip {
        let tip_painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Tooltip,
            egui::Id::new("nexus-living-map-tooltip"),
        ));
        let galley = tip_painter.layout(
            text,
            theme::font_ui_regular(ctx, 12.0),
            theme::TEXT_PRIMARY,
            280.0,
        );
        let size = galley.size() + egui::vec2(16.0, 12.0);
        let mut pos = anchor + egui::vec2(14.0, -size.y * 0.5);
        pos.x = pos
            .x
            .clamp(rect.left() + 8.0, (rect.right() - size.x - 8.0).max(8.0));
        pos.y = pos
            .y
            .clamp(rect.top() + 8.0, (rect.bottom() - size.y - 8.0).max(8.0));
        let box_rect = egui::Rect::from_min_size(pos, size);
        tip_painter.rect(
            box_rect,
            egui::CornerRadius::same(6),
            egui::Color32::from_rgba_unmultiplied(14, 19, 25, 248),
            egui::Stroke::new(1.3, accent),
            egui::StrokeKind::Inside,
        );
        tip_painter.galley(
            box_rect.min + egui::vec2(8.0, 6.0),
            galley,
            theme::TEXT_PRIMARY,
        );
    }

    clicked_target
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn globe_badges_hide_behind_the_horizon_at_every_zoom() {
        let badge = lat_lon_to_vec3(0.0, 0.0, GLOBE_RADIUS + 0.028);
        for distance in [2.6, 3.85, 5.1, 7.0] {
            let facing = lat_lon_to_vec3(0.0, 0.0, distance);
            assert!(globe_badge_visible(badge, facing), "front at {distance}");
            // 78 degrees away: past the horizon even from the farthest zoom.
            let side = lat_lon_to_vec3(0.0, 78.0, distance);
            assert!(!globe_badge_visible(badge, side), "behind at {distance}");
        }
        // Close up the horizon is nearer: 50 degrees is already hidden.
        let close = lat_lon_to_vec3(0.0, 50.0, 2.6);
        assert!(!globe_badge_visible(badge, close));
    }

    #[test]
    fn vec3_to_lat_lon_inverts_lat_lon_to_vec3() {
        for (lat, lon) in [
            (41.9, 12.5),
            (40.71, -74.01),
            (35.68, 139.65),
            (-33.87, 151.21),
            (-34.60, -58.38),
            (0.0, 0.0),
        ] {
            let p = lat_lon_to_vec3(lat, lon, GLOBE_RADIUS);
            let (got_lat, got_lon) = vec3_to_lat_lon(p).expect("finite");
            assert!((got_lat - lat).abs() < 1e-3, "lat {lat} -> {got_lat}");
            assert!((got_lon - lon).abs() < 1e-3, "lon {lon} -> {got_lon}");
        }
    }

    #[test]
    fn resolve_free_region_site_places_multiple_plants_without_overlap_on_land() {
        let shapes = crate::countries::load_countries().expect("countries");
        let land_index = CountryLandIndex::from_shapes(&shapes);
        let mut nations: Vec<NationEconomy> = crate::economy::world_isos()
            .map(|iso| crate::economy::economy_for(iso).expect(iso))
            .collect();
        let market = crate::economy::GlobalMarket::default();
        let wars = crate::war::ActiveWars::default();
        let diplomacy = crate::diplomacy::DiplomacyState::default();
        // Give Italy plenty of treasury to test 5 consecutive regional pill builds.
        if let Some(it) = nations.iter_mut().find(|n| n.iso_num == "380") {
            it.treasury_b = 500.0;
        }
        // Repeated clicks on Lombardia's fixed pill anchor (45.6, 9.7) must
        // each pick a distinct, strictly on-land coordinate with zero overlap.
        let mut built_coords: Vec<(f32, f32)> = Vec::new();
        for slot in 0..5 {
            let italy = nations.iter().find(|n| n.iso_num == "380").expect("italy");
            let (lat, lon) = resolve_free_region_site(italy, "380", 45.6, 9.7, Some(&land_index))
                .unwrap_or_else(|| panic!("slot {slot} failed to find free site"));
            assert!(
                land_index.contains_point("380", f64::from(lon), f64::from(lat)),
                "slot {slot} site ({lat}, {lon}) landed outside Italy"
            );
            for &(prev_lat, prev_lon) in &built_coords {
                assert!(
                    (prev_lat - lat).abs() > 0.01 || (prev_lon - lon).abs() > 0.01,
                    "slot {slot} overlapped previous site ({prev_lat}, {prev_lon})"
                );
            }
            let res = crate::economy::build_player_plant_in_region(
                "380",
                &mut nations,
                &market,
                &wars,
                &diplomacy,
                0,
                "solar",
                Some("Lombardia".into()),
                Some(8),
                Some(lat),
                Some(lon),
                true,
                Some(&land_index),
            );
            assert!(res.is_ok(), "slot {slot} build failed: {res:?}");
            built_coords.push((lat, lon));
        }
        assert_eq!(built_coords.len(), 5);

        // Even an offshore anchor (Tyrrhenian Sea) falls back cleanly onto land.
        let italy = nations.iter().find(|n| n.iso_num == "380").expect("italy");
        let (lat, lon) = resolve_free_region_site(italy, "380", 40.2, 11.2, Some(&land_index))
            .expect("offshore fallback should find Italian land");
        assert!(land_index.contains_point("380", f64::from(lon), f64::from(lat)));
        assert!(italy.plant_at(lat, lon).is_none());
    }
}
