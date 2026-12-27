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
            let world = camera.viewport_to_world_2d(cam_transform, cursor).ok()?;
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

/// Draws crisp 2D energy-plant badges for the player and selected nation on the
/// 2D flat map (and when zoomed in on the 3D globe). Returns the hovered plant's
/// metadata so `draw_hover_tooltip` displays its tooltip seamlessly.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_plant_badges_overlay(
    ctx: &egui::Context,
    view: MapView,
    visible: bool,
    cameras: &Query<(&Camera, &GlobalTransform)>,
    economies: &Query<(&Nation, &mut NationEconomy)>,
    selected_iso: Option<&str>,
    land_index: Option<&CountryLandIndex>,
    block: &ShellPointerBlock,
) -> Option<PlantMarkerInfo> {
    if !visible || block.modal_open {
        return None;
    }
    let (camera, cam_transform) = cameras.iter().next()?;
    let rect = ctx.viewport_rect();
    let pointer = ctx.input(|i| i.pointer.hover_pos());
    let cam_pos = cam_transform.translation();
    let cam_dir = cam_pos.normalize_or_zero();
    let radius = match view {
        MapView::Map => 8.5,
        MapView::Globe => 7.5,
    };

    let mut wanted_isos: Vec<String> = vec![player_iso().to_string()];
    if let Some(sel) = selected_iso {
        if sel != player_iso() {
            wanted_isos.push(sel.to_string());
        }
    }

    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        egui::Id::new("plant-badges"),
    ));
    let mut hovered_info: Option<PlantMarkerInfo> = None;

    for iso in &wanted_isos {
        let Some((nation, economy)) = economies.iter().find(|(n, _)| n.iso_num == *iso) else {
            continue;
        };
        let plants = resolve_nation_plant_coords(&nation.iso_num, economy, land_index);
        for (plant, lat, lon) in plants {
            let world = match view {
                MapView::Map => {
                    let p = crate::map::flat_project(lon as f64, lat as f64);
                    Vec3::new(p.x, p.y, 0.012)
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
            let is_hovered = pointer.is_some_and(|p| p.distance(pos) <= radius + 3.5);
            paint_plant_badge(
                &painter,
                pos,
                radius,
                plant.kind,
                plant.build_days_left > 0,
                is_hovered,
            );
            if is_hovered {
                hovered_info = Some(PlantMarkerInfo::from_plant(
                    &nation.iso_num,
                    &nation.name,
                    economy.population_m,
                    plant,
                ));
            }
        }
    }
    hovered_info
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
            let cam_dir = cam_transform.translation().normalize_or_zero();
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
                        if w.normalize_or_zero().dot(cam_dir) <= 0.22 {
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
            Some(lat),
            Some(lon),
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
        land_index
            .is_none_or(|idx| idx.contains_point(player_iso(), f64::from(lon), f64::from(lat)))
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
}
