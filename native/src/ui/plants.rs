//! 2D vector power-plant badges (Map + Globe) and interactive Geopolitical-style
//! map/globe site placement mode (Issue #69).

use std::f32::consts::TAU;

use super::*;
use crate::countries::{lat_lon_to_vec3, CountryLandIndex};
use crate::economy::PlantKind;
use crate::globe::{resolve_nation_plant_coords, PlantMarkerInfo, GLOBE_RADIUS};
use crate::picking::cursor_world_to_lon_lat;

#[derive(Resource, Default, Clone, Debug)]
pub struct PlantPlacementState {
    pub pending_kind: Option<&'static str>,
    pub selected_region: Option<String>,
}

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

/// Draws crisp 2D energy-plant badges for the player and selected nation on the
/// 2D flat map (and when zoomed in on the 3D globe), aligned with 3D miniature
/// positions so clicking any 3D power plant opens Energia directly.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_plant_badges_overlay(
    ctx: &egui::Context,
    view: MapView,
    visible: bool,
    cameras: &Query<(&Camera, &GlobalTransform)>,
    economies: &Query<(&Nation, &mut NationEconomy)>,
    selected_iso: Option<&str>,
    cities: Option<&crate::cities::WorldCities>,
    land_index: Option<&CountryLandIndex>,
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
    let cam_dir = cam_pos.normalize_or_zero();
    let radius = match view {
        MapView::Map => 8.5,
        MapView::Globe => 7.5,
    };

    // Only render energy badges/hitboxes for the player's own nation (never foreign nations').
    let wanted_isos: [&str; 1] = [player_iso()];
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
        let plants = crate::globe::select_representative_plants(resolve_nation_plant_coords(
            &nation.iso_num,
            economy,
            land_index,
        ));
        for (plant, raw_lat, raw_lon) in plants {
            let (lat, lon) = if view == MapView::Map {
                crate::world3d::infra::separate_plant_from_cities(
                    &nation.iso_num,
                    raw_lat,
                    raw_lon,
                    cities,
                    land_index,
                )
            } else {
                (raw_lat, raw_lon)
            };
            let world = match view {
                MapView::Map => {
                    let p = crate::map::flat_project(lon as f64, lat as f64);
                    Vec3::new(p.x, p.y, 0.014)
                }
                MapView::Globe => {
                    let w = lat_lon_to_vec3(lat, lon, GLOBE_RADIUS + 0.028);
                    if w.normalize_or_zero().dot(cam_dir) <= 0.18 {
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
            let hit_r = if close_3d_map {
                radius + 9.0
            } else {
                radius + 4.5
            };
            let is_hovered = pointer.is_some_and(|p| p.distance(pos) <= hit_r);
            // When zoomed into the 2.5D flat map (camera tilted), keep the 3D
            // power plant unobstructed; show crisp highlight ring only on hover.
            if close_3d_map {
                if is_hovered {
                    let accent = plant_color32(plant.kind);
                    painter.circle_stroke(pos, radius + 4.0, egui::Stroke::new(2.0, accent));
                }
            } else {
                paint_plant_badge(
                    &painter,
                    pos,
                    radius,
                    plant.kind,
                    plant.build_days_left > 0,
                    is_hovered,
                );
            }
            if is_hovered {
                hovered_info = Some(PlantMarkerInfo::from_plant(
                    &nation.iso_num,
                    &nation.name,
                    economy.population_m,
                    plant,
                ));
                if clicked_frame && iso == player_iso() {
                    clicked_plant_region = Some(None);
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
    let Some(kind_key) = placement.pending_kind else {
        return;
    };
    let Some(kind) = kind_from_key(kind_key) else {
        placement.pending_kind = None;
        return;
    };
    let opt = PLANT_BUILD_OPTIONS.iter().find(|o| o.kind == kind_key);
    let title = opt.map_or(kind.label_it(), |o| o.name);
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

    let mut cancel = false;
    let mut auto_place = false;
    let banner = egui::Area::new(egui::Id::new("plant-placement-banner"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_TOP, [0.0, 68.0])
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(egui::Color32::from_rgba_unmultiplied(18, 24, 32, 246))
                .stroke(egui::Stroke::new(1.5, theme::ACCENT_BRASS))
                .corner_radius(egui::CornerRadius::same(theme::RADIUS_MD))
                .shadow(theme::shadow_glass())
                .inner_margin(egui::Margin::symmetric(14, 9))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        crate::icons::icon(ui, Icon::Zap, 16.0, theme::ACCENT_AMBER);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.label(
                                egui::RichText::new(format!("Posiziona: {title}"))
                                    .size(12.5)
                                    .strong()
                                    .color(theme::TEXT_PRIMARY),
                            );
                            ui.label(
                                egui::RichText::new(format!(
                                    "{stats_line} — Clicca sulla terraferma nazionale per costruire"
                                ))
                                .size(10.5)
                                .color(theme::TEXT_SECONDARY),
                            );
                        });
                        if theme::button(
                            ui,
                            "Posiziona Auto",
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
            &world.0, &world.2, &world.4, &world.5, clock, economies, kind_key,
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
    let over_ui_now = pointer_opt.is_some_and(|pointer| {
        let point_v2 = Vec2::new(pointer.x, pointer.y);
        banner.response.rect.contains(pointer)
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
            .any(|r| r.contains(point_v2))
    });
    if !block.modal_open {
        if let (Some(idx), Some(econ), Some(iso2)) = (
            province_index,
            player_nation(economies),
            crate::cities::iso_num_to_iso2(player_iso()),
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
        let resolved_coords = player_nation(economies)
            .and_then(|econ| resolve_free_region_site(&econ, player_iso(), lat, lon, land_index));
        let (site_lat, site_lon) = match resolved_coords {
            Some((la, lo)) => (Some(la), Some(lo)),
            None => (None, None),
        };
        notice.message = run_plant_in_region(
            &world.0,
            &world.2,
            &world.4,
            &world.5,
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

    let hit = pointer_to_lat_lon(view, camera, cam_transform, pointer);
    let valid_land = hit.is_some_and(|(lat, lon)| {
        land_index.is_none_or(|idx| {
            idx.contains_point(player_iso(), f64::from(lon), f64::from(lat))
                || economies.iter().any(|(_, e)| {
                    e.annexed
                        && e.controller_iso == player_iso()
                        && idx.contains_point(&e.iso_num, f64::from(lon), f64::from(lat))
                })
        })
    });

    // Resolve the real region under the cursor and its regional energy slot usage.
    let hovered_region: Option<(String, usize, u8)> =
        hit.filter(|_| valid_land).and_then(|(lat, lon)| {
            let idx = province_index?;
            let (_, prov) =
                crate::map::find_province_with_index(idx, f64::from(lon), f64::from(lat))?;
            let (_, _, _, area) = crate::map::province_anchor(prov);
            let base = crate::economy::base_region_slots(&prov.name, area);
            let econ = player_nation(economies)?;
            let max_s = econ.region_max_slots(&prov.name, base);
            let used = econ.region_used_slots(&prov.name);
            Some((prov.name.clone(), used, max_s))
        });
    let region_has_slot = hovered_region
        .as_ref()
        .is_none_or(|(_, used, max_s)| *used < *max_s as usize);
    let can_place_here = valid_land && region_has_slot;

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
    paint_plant_badge(&painter, pointer, 9.5, kind, false, true);
    let hint_text = if !valid_land {
        "Fuori dalla terraferma nazionale".to_string()
    } else if let Some((ref rname, used, max_s)) = hovered_region {
        if used >= max_s as usize {
            format!("{rname} PIENA ({used}/{max_s} slot)")
        } else {
            format!("{rname} ({used}/{max_s} slot) · Clicca per costruire")
        }
    } else {
        "Clicca per costruire qui".to_string()
    };
    let label_pos = pointer + egui::vec2(0.0, 24.0);
    let galley = painter.layout_no_wrap(hint_text, theme::font_ui_bold(ctx, 12.0), ring_color);
    let pill = egui::Rect::from_center_size(label_pos, galley.size() + egui::vec2(14.0, 6.0));
    painter.rect(
        pill,
        egui::CornerRadius::same(5),
        egui::Color32::from_rgba_unmultiplied(12, 16, 22, 238),
        egui::Stroke::new(1.2, ring_color),
        egui::StrokeKind::Inside,
    );
    painter.galley(pill.center() - galley.size() * 0.5, galley, ring_color);

    // Primary click (short click without drag) confirms placement.
    let primary_clicked = ctx.input(|i| i.pointer.primary_clicked());
    if primary_clicked {
        if let Some((lat, lon)) = hit {
            if can_place_here {
                sfx.play(SfxKind::UiClick);
                let (reg_name, reg_max) = match hovered_region {
                    Some((r, _, max_s)) => (Some(r), Some(max_s)),
                    None => (None, None),
                };
                if let Some(ref r) = reg_name {
                    placement.selected_region = Some(r.clone());
                }
                notice.message = run_plant_in_region(
                    &world.0,
                    &world.2,
                    &world.4,
                    &world.5,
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
                } else {
                    "Regione piena: scegli un'altra regione o espandi gli slot nel pannello Energia."
                        .into()
                };
            }
        }
    }
}

/// Living Tactical Map Overlay: projects Physical Energy/Gas Grid Conduits,
/// Progressive Provincial War Frontlines (`admin1.json`), Sanction Rings,
/// Global Strategic Chokepoints, Sovereign AI Data Centers, and Regional
/// Protests/Grid Stress onto both 2D Map & 3D Globe.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_nexus_map_overlay(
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
    land_borders: Option<&crate::map::MapLandBorders>,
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
                Vec3::new(p.x, p.y, 0.016)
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
                let plants = crate::globe::select_representative_plants(
                    resolve_nation_plant_coords(&econ.iso_num, econ, land_index),
                );
                for (idx, (plant, raw_lat, raw_lon)) in plants.into_iter().enumerate() {
                    let (lat, lon) = if view == MapView::Map {
                        crate::world3d::infra::separate_plant_from_cities(
                            &econ.iso_num,
                            raw_lat,
                            raw_lon,
                            cities,
                            land_index,
                        )
                    } else {
                        (raw_lat, raw_lon)
                    };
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
                    let (lat, lon) = if view == MapView::Map {
                        crate::world3d::infra::separate_plant_from_cities(
                            &econ.iso_num,
                            dc.lat,
                            dc.lon,
                            cities,
                            land_index,
                        )
                    } else {
                        (dc.lat, dc.lon)
                    };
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

    // 0B. Physical Provincial War Frontlines (`admin1.json`): progressively
    //     advances in real time across whichever side is losing ground
    //     (attacker_progress in -100..+100: >0 = attacker advances into defender;
    //     <0 = defender counter-attacks into attacker!), shaded with the
    //     advancing nation's actual political color + clickable Front marker!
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
        let p_norm = (front.attacker_progress / 100.0).clamp(-1.0, 1.0) as f32;
        let geo = crate::world3d::military::compute_war_frontline(
            &front.attacker,
            &front.defender,
            (att.lat as f32, att.lon as f32),
            (def.lat as f32, def.lon as f32),
            front.attacker_progress,
            land_borders,
        );
        // Advancing side conquers border provinces of the losing side in real time!
        let (advancing_iso, losing_iso, advancing_anchor, adv_fraction) = if p_norm >= 0.0 {
            (
                front.attacker.as_str(),
                front.defender.as_str(),
                (att.lat as f32, att.lon as f32),
                p_norm,
            )
        } else {
            (
                front.defender.as_str(),
                front.attacker.as_str(),
                (def.lat as f32, def.lon as f32),
                -p_norm,
            )
        };
        let adv_col_srgba = crate::countries::nation_color(advancing_iso).to_srgba();
        let adv_r = (adv_col_srgba.red * 255.0).round().clamp(0.0, 255.0) as u8;
        let adv_g = (adv_col_srgba.green * 255.0).round().clamp(0.0, 255.0) as u8;
        let adv_b = (adv_col_srgba.blue * 255.0).round().clamp(0.0, 255.0) as u8;

        if view == MapView::Map {
            if let (Some(idx), Some(losing_iso2)) =
                (province_index, crate::cities::iso_num_to_iso2(losing_iso))
            {
                // Sort losing country's provinces by distance from the shared border /
                // advancing anchor so conquest rolls organically province-by-province!
                let mut target_provs: Vec<(&crate::map::ProvinceShape, f32)> = idx
                    .provinces
                    .iter()
                    .filter(|p| p.iso2.eq_ignore_ascii_case(losing_iso2))
                    .map(|p| {
                        let (_, plat, plon, _) = crate::map::province_anchor(p);
                        // Distance to the initial border contact + advancing side
                        let d_contact =
                            (plat - geo.contact.0).powi(2) + (plon - geo.contact.1).powi(2);
                        let d_att = (plat - advancing_anchor.0).powi(2)
                            + (plon - advancing_anchor.1).powi(2);
                        (p, d_contact * 0.65 + d_att * 0.35)
                    })
                    .collect();
                target_provs.sort_by(|a, b| a.1.total_cmp(&b.1));
                let occupied_count = if adv_fraction < 0.02 {
                    1usize.min(target_provs.len())
                } else {
                    ((target_provs.len() as f32) * (0.06 + adv_fraction * 0.90))
                        .round()
                        .clamp(1.0, target_provs.len().max(1) as f32) as usize
                };
                let front_stroke =
                    egui::Stroke::new(2.0, egui::Color32::from_rgba_unmultiplied(238, 92, 74, 215));
                let conquer_fill = egui::Color32::from_rgba_unmultiplied(adv_r, adv_g, adv_b, 138);
                let hatch_stroke = egui::Stroke::new(
                    1.2,
                    egui::Color32::from_rgba_unmultiplied(adv_r, adv_g, adv_b, 200),
                );
                for (prov, _) in target_provs.into_iter().take(occupied_count) {
                    for ring in &prov.rings {
                        // Draw real-time advancing conquest perimeter + crisp occupied fill!
                        let mut screen_pts: Vec<egui::Pos2> = Vec::with_capacity(ring.len());
                        for pair in ring.windows(2) {
                            if pair[0] == pair[1] {
                                continue;
                            }
                            for (pa, pb) in crate::map::clipped_segment_pieces(pair[0], pair[1]) {
                                let (Ok(va), Ok(vb)) = (
                                    camera.world_to_viewport(
                                        cam_transform,
                                        Vec3::new(pa.x, pa.y, 0.026),
                                    ),
                                    camera.world_to_viewport(
                                        cam_transform,
                                        Vec3::new(pb.x, pb.y, 0.026),
                                    ),
                                ) else {
                                    continue;
                                };
                                let a = egui::pos2(va.x, va.y);
                                let b = egui::pos2(vb.x, vb.y);
                                if rect.expand(40.0).contains(a) || rect.expand(40.0).contains(b) {
                                    painter.line_segment([a, b], front_stroke);
                                    screen_pts.push(a);
                                }
                            }
                        }
                        if screen_pts.len() >= 3 && screen_pts.len() <= 64 {
                            // Subtle advancing-color interior tint on captured border provinces
                            let center = screen_pts
                                .iter()
                                .fold(egui::Vec2::ZERO, |acc, p| acc + p.to_vec2())
                                / screen_pts.len() as f32;
                            let c_pos = egui::pos2(center.x, center.y);
                            let radius = screen_pts
                                .iter()
                                .map(|p| p.distance(c_pos))
                                .fold(0.0f32, f32::max)
                                .clamp(5.0, 26.0);
                            painter.circle_filled(c_pos, radius * 0.62, conquer_fill);
                        }
                    }
                    let (_, plat, plon, _) = crate::map::province_anchor(prov);
                    if let Some(c) = project_geo(plat, plon, 0.018) {
                        for off in [-7.0_f32, 0.0, 7.0] {
                            painter.line_segment(
                                [
                                    c + egui::vec2(off - 4.5, 4.5),
                                    c + egui::vec2(off + 4.5, -4.5),
                                ],
                                hatch_stroke,
                            );
                        }
                    }
                }
            }
        }
        // Clickable War Front badge riding directly on the real moving contact line!
        let (mid_lat, mid_lon) = geo.contact;
        if let Some(fpos) = project_geo(mid_lat, mid_lon, 0.036) {
            let status_txt = if front.attacker_progress.abs() < 1.5 {
                "Stallo".to_string()
            } else if front.attacker_progress > 0.0 {
                format!("{} +{:.0}%", att.name, front.attacker_progress.abs())
            } else {
                format!("{} +{:.0}%", def.name, front.attacker_progress.abs())
            };
            let tag = format!("FRONTE {} · {}", def.name.to_uppercase(), status_txt);
            let galley =
                painter.layout_no_wrap(tag, theme::font_ui_bold(ctx, 10.0), theme::TEXT_PRIMARY);
            let badge_pos = fpos + egui::vec2(0.0, -40.0);
            let pill_rect =
                egui::Rect::from_center_size(badge_pos, galley.size() + egui::vec2(12.0, 5.0));
            let hovered = !over_shell
                && pointer
                    .is_some_and(|p| pill_rect.expand(4.0).contains(p) || p.distance(fpos) <= 14.0);
            painter.rect(
                pill_rect,
                egui::CornerRadius::same(4),
                egui::Color32::from_rgba_unmultiplied(32, 14, 16, 236),
                egui::Stroke::new(if hovered { 1.8 } else { 1.2 }, theme::ACCENT_CRIMSON),
                egui::StrokeKind::Inside,
            );
            painter.galley(
                pill_rect.center() - galley.size() * 0.5,
                galley,
                theme::TEXT_PRIMARY,
            );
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
            if clicked_frame {
                clicked_target = Some(LivingMapClick::Chokepoint);
            }
        }
    }

    // 2. Sovereign AI Super-Data Centers on player's regions (clickable -> Energia).
    for dc in &nexus.ai_datacenters {
        let (dc_lat, dc_lon) = if view == MapView::Map {
            crate::world3d::infra::separate_plant_from_cities(
                player_iso(),
                dc.lat,
                dc.lon,
                cities,
                land_index,
            )
        } else {
            (dc.lat, dc.lon)
        };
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
