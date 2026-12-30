//! Crisp procedural 3:2 vector flags for all 173 sovereign nations in
//! `world_2026.json`, painted directly via `egui::Painter` with zero external
//! image dependencies.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy_egui::egui::{self, Color32, CornerRadius, Pos2, Rect, Shape, Stroke, StrokeKind};

// Unified HOI4 War Room painterly textile palette — rich oil-canvas tones
// matching our HOI4 leader portraits (warm parchment ivory, Prussian navy,
// woven crimson, antique brass gold, deep emerald, warm charcoal).
const RED: Color32 = Color32::from_rgb(184, 42, 46);
const CRIMSON: Color32 = Color32::from_rgb(148, 28, 42);
const MAROON: Color32 = Color32::from_rgb(122, 24, 52);
const ORANGE: Color32 = Color32::from_rgb(208, 114, 38);
const SAFFRON: Color32 = Color32::from_rgb(218, 138, 48);
const GOLD: Color32 = Color32::from_rgb(216, 174, 54);
const YELLOW: Color32 = Color32::from_rgb(226, 188, 56);
const GREEN: Color32 = Color32::from_rgb(32, 118, 62);
const DARK_GREEN: Color32 = Color32::from_rgb(22, 86, 48);
const LIGHT_GREEN: Color32 = Color32::from_rgb(64, 148, 74);
const TEAL: Color32 = Color32::from_rgb(26, 132, 148);
const SKY: Color32 = Color32::from_rgb(88, 152, 204);
const BLUE: Color32 = Color32::from_rgb(32, 78, 148);
const NAVY: Color32 = Color32::from_rgb(22, 44, 96);
const ROYAL: Color32 = Color32::from_rgb(26, 58, 132);
const WHITE: Color32 = Color32::from_rgb(232, 226, 212);
const BLACK: Color32 = Color32::from_rgb(28, 28, 30);

/// Allocates a 3:2 flag widget of height `height` and paints the nation's flag.
pub fn draw_flag(ui: &mut egui::Ui, iso_num: &str, height: f32) -> Rect {
    let width = (height * 1.5).round();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        paint_flag(ui.painter(), rect, iso_num);
    }
    rect
}

/// Paints a nation's flag into `rect` with a subtle dark frame so light bands
/// stay sharply delimited against dark UI panels.
pub fn paint_flag(painter: &egui::Painter, rect: Rect, iso_num: &str) {
    let clipped = painter.with_clip_rect(rect);
    let r = rect;
    match iso_num {
        // --- Europe ---
        "380" => v_stripes(&clipped, r, &[GREEN, WHITE, RED]), // Italia
        "250" => v_stripes(&clipped, r, &[ROYAL, WHITE, RED]), // Francia
        "276" => h_stripes(&clipped, r, &[BLACK, RED, GOLD]),  // Germania
        "826" => paint_union_jack(&clipped, r),                // Regno Unito
        "724" => {
            // Spagna (1:2:1 + stemma)
            h_stripes_w(&clipped, r, &[(RED, 1.0), (GOLD, 2.0), (RED, 1.0)]);
            paint_shield(&clipped, r, 0.30, 0.50, 0.12, 0.24, CRIMSON, GOLD);
        }
        "620" => {
            // Portogallo (2:3 verde/rosso + sfera armillare)
            v_stripes_w(&clipped, r, &[(DARK_GREEN, 2.0), (RED, 3.0)]);
            let c = pt(r, 0.40, 0.50);
            clipped.circle_filled(c, r.height() * 0.20, GOLD);
            clipped.circle_filled(c, r.height() * 0.13, RED);
            clipped.circle_filled(c, r.height() * 0.08, WHITE);
        }
        "528" => h_stripes(&clipped, r, &[RED, WHITE, BLUE]), // Paesi Bassi
        "056" => v_stripes(&clipped, r, &[BLACK, YELLOW, RED]), // Belgio
        "442" => h_stripes(&clipped, r, &[RED, WHITE, SKY]),  // Lussemburgo
        "756" => {
            // Svizzera
            clipped.rect_filled(r, 0.0, RED);
            let cx = r.center().x;
            let cy = r.center().y;
            let arm = r.height() * 0.30;
            let thick = r.height() * 0.19;
            clipped.rect_filled(
                Rect::from_center_size(Pos2::new(cx, cy), egui::vec2(thick, arm * 2.0)),
                0.0,
                WHITE,
            );
            clipped.rect_filled(
                Rect::from_center_size(Pos2::new(cx, cy), egui::vec2(arm * 2.0, thick)),
                0.0,
                WHITE,
            );
        }
        "040" => h_stripes(&clipped, r, &[RED, WHITE, RED]), // Austria
        "372" => v_stripes(&clipped, r, &[GREEN, WHITE, ORANGE]), // Irlanda
        "616" => h_stripes(&clipped, r, &[WHITE, RED]),      // Polonia
        "203" => {
            // Repubblica Ceca
            h_stripes(&clipped, r, &[WHITE, RED]);
            hoist_triangle(&clipped, r, 0.48, BLUE);
        }
        "703" => {
            // Slovacchia
            h_stripes(&clipped, r, &[WHITE, BLUE, RED]);
            paint_shield(&clipped, r, 0.31, 0.50, 0.15, 0.34, RED, WHITE);
        }
        "348" => h_stripes(&clipped, r, &[RED, WHITE, GREEN]), // Ungheria
        "642" => v_stripes(&clipped, r, &[BLUE, YELLOW, RED]), // Romania (brighter cobalt blue vs Chad's deep navy)
        "100" => h_stripes(&clipped, r, &[WHITE, GREEN, RED]), // Bulgaria
        "300" => {
            // Grecia
            h_stripes(
                &clipped,
                r,
                &[BLUE, WHITE, BLUE, WHITE, BLUE, WHITE, BLUE, WHITE, BLUE],
            );
            let canton = subrect(r, 0.0, 0.0, 0.40, 5.0 / 9.0);
            clipped.rect_filled(canton, 0.0, BLUE);
            let t = canton.height() * 0.22;
            clipped.rect_filled(
                Rect::from_center_size(canton.center(), egui::vec2(t, canton.height())),
                0.0,
                WHITE,
            );
            clipped.rect_filled(
                Rect::from_center_size(canton.center(), egui::vec2(canton.width(), t)),
                0.0,
                WHITE,
            );
        }
        "191" => {
            // Croazia
            h_stripes(&clipped, r, &[RED, WHITE, BLUE]);
            paint_shield(&clipped, r, 0.50, 0.50, 0.14, 0.30, RED, WHITE);
        }
        "705" => {
            // Slovenia
            h_stripes(&clipped, r, &[WHITE, BLUE, RED]);
            paint_shield(&clipped, r, 0.26, 0.35, 0.11, 0.24, BLUE, WHITE);
        }
        "688" => {
            // Serbia
            h_stripes(&clipped, r, &[RED, BLUE, WHITE]);
            paint_shield(&clipped, r, 0.34, 0.50, 0.14, 0.34, CRIMSON, GOLD);
        }
        "070" => {
            // Bosnia ed Erzegovina
            clipped.rect_filled(r, 0.0, ROYAL);
            clipped.add(Shape::convex_polygon(
                vec![pt(r, 0.28, 0.0), pt(r, 0.78, 0.0), pt(r, 0.78, 1.0)],
                GOLD,
                Stroke::NONE,
            ));
            for i in 0..6 {
                let f = i as f32 / 5.0;
                paint_star(
                    &clipped,
                    pt(r, 0.22 + f * 0.48, 0.08 + f * 0.84),
                    r.height() * 0.06,
                    WHITE,
                );
            }
        }
        "008" => {
            // Albania
            clipped.rect_filled(r, 0.0, RED);
            let c = r.center();
            clipped.circle_filled(c, r.height() * 0.22, BLACK);
            clipped.circle_filled(pt(r, 0.43, 0.34), r.height() * 0.08, BLACK);
            clipped.circle_filled(pt(r, 0.57, 0.34), r.height() * 0.08, BLACK);
        }
        "807" => {
            // Macedonia del Nord
            clipped.rect_filled(r, 0.0, RED);
            for angle_deg in [0.0f32, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0] {
                let a = angle_deg.to_radians();
                let tip = Pos2::new(
                    r.center().x + a.cos() * r.width() * 0.6,
                    r.center().y + a.sin() * r.height() * 0.6,
                );
                clipped.line_segment(
                    [r.center(), tip],
                    Stroke::new((r.height() * 0.11).max(1.2), YELLOW),
                );
            }
            clipped.circle_filled(r.center(), r.height() * 0.21, RED);
            clipped.circle_filled(r.center(), r.height() * 0.16, YELLOW);
        }
        "499" => {
            // Montenegro
            clipped.rect_filled(r, 0.0, GOLD);
            clipped.rect_filled(r.shrink((r.height() * 0.08).max(1.0)), 0.0, CRIMSON);
            paint_shield(&clipped, r, 0.50, 0.50, 0.18, 0.34, GOLD, BLUE);
        }
        "498" => {
            // Moldavia
            v_stripes(&clipped, r, &[BLUE, YELLOW, RED]);
            paint_shield(
                &clipped,
                r,
                0.50,
                0.50,
                0.12,
                0.26,
                Color32::from_rgb(122, 74, 34),
                GOLD,
            );
        }
        "196" => {
            // Cipro
            clipped.rect_filled(r, 0.0, WHITE);
            clipped.add(Shape::ellipse_filled(
                pt(r, 0.50, 0.46),
                egui::vec2(r.width() * 0.22, r.height() * 0.14),
                ORANGE,
            ));
            clipped.line_segment(
                [pt(r, 0.36, 0.72), pt(r, 0.64, 0.72)],
                Stroke::new((r.height() * 0.07).max(1.0), DARK_GREEN),
            );
        }
        "752" => nordic_cross(&clipped, r, BLUE, YELLOW, None), // Svezia
        "578" => nordic_cross(&clipped, r, RED, NAVY, Some(WHITE)), // Norvegia
        "246" => nordic_cross(&clipped, r, WHITE, ROYAL, None), // Finlandia
        "208" => nordic_cross(&clipped, r, RED, WHITE, None),   // Danimarca
        "352" => nordic_cross(&clipped, r, ROYAL, RED, Some(WHITE)), // Islanda
        "233" => h_stripes(&clipped, r, &[BLUE, BLACK, WHITE]), // Estonia
        "428" => h_stripes_w(&clipped, r, &[(MAROON, 2.0), (WHITE, 1.0), (MAROON, 2.0)]), // Lettonia
        "440" => h_stripes(&clipped, r, &[GOLD, GREEN, RED]), // Lituania
        "643" => h_stripes(&clipped, r, &[WHITE, BLUE, RED]), // Russia
        "804" => h_stripes(&clipped, r, &[BLUE, YELLOW]),     // Ucraina
        "112" => {
            // Bielorussia
            h_stripes_w(&clipped, r, &[(RED, 2.0), (GREEN, 1.0)]);
            clipped.rect_filled(subrect(r, 0.0, 0.0, 0.14, 1.0), 0.0, WHITE);
            clipped.rect_filled(subrect(r, 0.03, 0.0, 0.08, 1.0), 0.0, RED);
        }
        "268" => {
            // Georgia (5 croci)
            clipped.rect_filled(r, 0.0, WHITE);
            let t = r.height() * 0.20;
            clipped.rect_filled(
                Rect::from_center_size(r.center(), egui::vec2(t, r.height())),
                0.0,
                RED,
            );
            clipped.rect_filled(
                Rect::from_center_size(r.center(), egui::vec2(r.width(), t)),
                0.0,
                RED,
            );
            for (fx, fy) in [(0.22, 0.22), (0.78, 0.22), (0.22, 0.78), (0.78, 0.78)] {
                let c = pt(r, fx, fy);
                let s = r.height() * 0.14;
                let w = (r.height() * 0.05).max(1.0);
                clipped.rect_filled(Rect::from_center_size(c, egui::vec2(w, s)), 0.0, RED);
                clipped.rect_filled(Rect::from_center_size(c, egui::vec2(s, w)), 0.0, RED);
            }
        }
        "051" => h_stripes(&clipped, r, &[RED, BLUE, ORANGE]), // Armenia
        "031" => {
            // Azerbaigian
            h_stripes(&clipped, r, &[SKY, RED, GREEN]);
            paint_crescent(&clipped, pt(r, 0.49, 0.50), r.height() * 0.12, WHITE, RED);
            paint_star(&clipped, pt(r, 0.56, 0.50), r.height() * 0.06, WHITE);
        }

        // --- Americas ---
        "840" => {
            // Stati Uniti (13 strisce + cantone blu con griglia stelle ben definita)
            let stripes: [Color32; 13] = [
                RED, WHITE, RED, WHITE, RED, WHITE, RED, WHITE, RED, WHITE, RED, WHITE, RED,
            ];
            h_stripes(&clipped, r, &stripes);
            let canton = subrect(r, 0.0, 0.0, 0.42, 7.0 / 13.0);
            clipped.rect_filled(canton, 0.0, NAVY);
            let dot_r = (canton.height() * 0.058).max(0.75);
            for row in 0..5 {
                let cols = if row % 2 == 0 { 6 } else { 5 };
                for col in 0..cols {
                    let fx = if row % 2 == 0 {
                        (col as f32 + 0.65) / 6.3
                    } else {
                        (col as f32 + 1.15) / 6.3
                    };
                    let fy = (row as f32 + 0.65) / 5.3;
                    clipped.circle_filled(
                        Pos2::new(
                            canton.left() + canton.width() * fx,
                            canton.top() + canton.height() * fy,
                        ),
                        dot_r,
                        WHITE,
                    );
                }
            }
        }
        "124" => {
            // Canada
            v_stripes_w(&clipped, r, &[(RED, 1.0), (WHITE, 2.0), (RED, 1.0)]);
            let c = r.center();
            let s = r.height() * 0.26;
            clipped.add(Shape::convex_polygon(
                vec![
                    Pos2::new(c.x, c.y - s),
                    Pos2::new(c.x + s * 0.75, c.y - s * 0.15),
                    Pos2::new(c.x + s * 0.45, c.y + s * 0.55),
                    Pos2::new(c.x - s * 0.45, c.y + s * 0.55),
                    Pos2::new(c.x - s * 0.75, c.y - s * 0.15),
                ],
                RED,
                Stroke::NONE,
            ));
            clipped.line_segment(
                [
                    Pos2::new(c.x, c.y + s * 0.45),
                    Pos2::new(c.x, c.y + s * 0.92),
                ],
                Stroke::new((r.height() * 0.06).max(1.0), RED),
            );
        }
        "484" => {
            // Messico
            v_stripes(&clipped, r, &[DARK_GREEN, WHITE, RED]);
            clipped.circle_filled(
                r.center(),
                r.height() * 0.13,
                Color32::from_rgb(138, 92, 46),
            );
        }
        "076" => {
            // Brasile
            clipped.rect_filled(r, 0.0, GREEN);
            clipped.add(Shape::convex_polygon(
                vec![
                    pt(r, 0.50, 0.12),
                    pt(r, 0.88, 0.50),
                    pt(r, 0.50, 0.88),
                    pt(r, 0.12, 0.50),
                ],
                YELLOW,
                Stroke::NONE,
            ));
            clipped.circle_filled(r.center(), r.height() * 0.22, NAVY);
            clipped.line_segment(
                [pt(r, 0.36, 0.46), pt(r, 0.64, 0.56)],
                Stroke::new((r.height() * 0.055).max(1.0), WHITE),
            );
        }
        "032" => {
            // Argentina
            h_stripes(&clipped, r, &[SKY, WHITE, SKY]);
            clipped.circle_filled(r.center(), r.height() * 0.12, GOLD);
        }
        "152" => {
            // Cile
            h_stripes(&clipped, r, &[WHITE, RED]);
            let canton = subrect(r, 0.0, 0.0, 0.36, 0.50);
            clipped.rect_filled(canton, 0.0, ROYAL);
            paint_star(&clipped, canton.center(), canton.height() * 0.28, WHITE);
        }
        "170" => h_stripes_w(&clipped, r, &[(YELLOW, 2.0), (ROYAL, 1.0), (RED, 1.0)]), // Colombia
        "604" => v_stripes(&clipped, r, &[RED, WHITE, RED]),                           // Perù
        "862" => {
            // Venezuela
            h_stripes(&clipped, r, &[YELLOW, ROYAL, RED]);
            for i in 0..5 {
                let f = (i as f32 - 2.0) * 0.08;
                clipped.circle_filled(
                    pt(r, 0.50 + f, 0.48 + f.abs() * 0.5),
                    (r.height() * 0.032).max(0.8),
                    WHITE,
                );
            }
        }
        "218" => {
            // Ecuador
            h_stripes_w(&clipped, r, &[(YELLOW, 2.0), (ROYAL, 1.0), (RED, 1.0)]);
            clipped.circle_filled(r.center(), r.height() * 0.12, GOLD);
        }
        "068" => h_stripes(&clipped, r, &[RED, YELLOW, GREEN]), // Bolivia
        "600" => {
            // Paraguay
            h_stripes(&clipped, r, &[RED, WHITE, ROYAL]);
            clipped.circle_filled(r.center(), r.height() * 0.10, GOLD);
        }
        "858" => {
            // Uruguay
            h_stripes(
                &clipped,
                r,
                &[WHITE, BLUE, WHITE, BLUE, WHITE, BLUE, WHITE, BLUE, WHITE],
            );
            let canton = subrect(r, 0.0, 0.0, 0.38, 5.0 / 9.0);
            clipped.rect_filled(canton, 0.0, WHITE);
            clipped.circle_filled(canton.center(), canton.height() * 0.28, GOLD);
        }
        "192" => {
            // Cuba
            h_stripes(&clipped, r, &[ROYAL, WHITE, ROYAL, WHITE, ROYAL]);
            hoist_triangle(&clipped, r, 0.46, RED);
            paint_star(&clipped, pt(r, 0.16, 0.50), r.height() * 0.12, WHITE);
        }
        "630" => {
            // Porto Rico
            h_stripes(&clipped, r, &[RED, WHITE, RED, WHITE, RED]);
            hoist_triangle(&clipped, r, 0.46, ROYAL);
            paint_star(&clipped, pt(r, 0.16, 0.50), r.height() * 0.12, WHITE);
        }
        "214" => {
            // Repubblica Dominicana
            clipped.rect_filled(subrect(r, 0.0, 0.0, 0.5, 0.5), 0.0, ROYAL);
            clipped.rect_filled(subrect(r, 0.5, 0.0, 0.5, 0.5), 0.0, RED);
            clipped.rect_filled(subrect(r, 0.0, 0.5, 0.5, 0.5), 0.0, RED);
            clipped.rect_filled(subrect(r, 0.5, 0.5, 0.5, 0.5), 0.0, ROYAL);
            let t = r.height() * 0.18;
            clipped.rect_filled(
                Rect::from_center_size(r.center(), egui::vec2(t, r.height())),
                0.0,
                WHITE,
            );
            clipped.rect_filled(
                Rect::from_center_size(r.center(), egui::vec2(r.width(), t)),
                0.0,
                WHITE,
            );
        }
        "591" => {
            // Panama
            clipped.rect_filled(r, 0.0, WHITE);
            clipped.rect_filled(subrect(r, 0.5, 0.0, 0.5, 0.5), 0.0, RED);
            clipped.rect_filled(subrect(r, 0.0, 0.5, 0.5, 0.5), 0.0, BLUE);
            paint_star(&clipped, pt(r, 0.25, 0.25), r.height() * 0.11, BLUE);
            paint_star(&clipped, pt(r, 0.75, 0.75), r.height() * 0.11, RED);
        }
        "188" => h_stripes_w(
            &clipped,
            r,
            &[
                (ROYAL, 1.0),
                (WHITE, 1.0),
                (RED, 2.0),
                (WHITE, 1.0),
                (ROYAL, 1.0),
            ],
        ), // Costa Rica
        "320" => {
            // Guatemala
            v_stripes(&clipped, r, &[SKY, WHITE, SKY]);
            clipped.circle_filled(r.center(), r.height() * 0.11, GREEN);
        }
        "222" => {
            // El Salvador (cobalt blue-white-cobalt + golden triangular emblem in green wreath)
            h_stripes(&clipped, r, &[BLUE, WHITE, BLUE]);
            clipped.circle_stroke(
                r.center(),
                r.height() * 0.13,
                Stroke::new((r.height() * 0.04).max(0.9), DARK_GREEN),
            );
            clipped.add(Shape::convex_polygon(
                vec![pt(r, 0.50, 0.41), pt(r, 0.56, 0.56), pt(r, 0.44, 0.56)],
                GOLD,
                Stroke::NONE,
            ));
        }
        "340" => {
            // Honduras (turquoise bands + 5 stars in quincunx X formation)
            h_stripes(&clipped, r, &[TEAL, WHITE, TEAL]);
            for (fx, fy) in [
                (0.50, 0.50),
                (0.39, 0.42),
                (0.61, 0.42),
                (0.39, 0.58),
                (0.61, 0.58),
            ] {
                paint_star(&clipped, pt(r, fx, fy), r.height() * 0.055, TEAL);
            }
        }
        "558" => {
            // Nicaragua (cerulean sky bands + golden-rimmed blue volcano triangle)
            h_stripes(&clipped, r, &[SKY, WHITE, SKY]);
            clipped.add(Shape::convex_polygon(
                vec![pt(r, 0.50, 0.39), pt(r, 0.57, 0.59), pt(r, 0.43, 0.59)],
                SKY,
                Stroke::new((r.height() * 0.035).max(0.9), GOLD),
            ));
        }
        "084" => {
            // Belize
            h_stripes_w(&clipped, r, &[(RED, 1.0), (ROYAL, 6.0), (RED, 1.0)]);
            clipped.circle_filled(r.center(), r.height() * 0.22, WHITE);
            clipped.circle_filled(r.center(), r.height() * 0.14, GREEN);
        }
        "044" => {
            // Bahamas
            h_stripes(&clipped, r, &[TEAL, YELLOW, TEAL]);
            hoist_triangle(&clipped, r, 0.44, BLACK);
        }
        "388" => {
            // Giamaica
            clipped.rect_filled(r, 0.0, GREEN);
            clipped.add(Shape::convex_polygon(
                vec![pt(r, 0.0, 0.0), pt(r, 0.50, 0.50), pt(r, 0.0, 1.0)],
                BLACK,
                Stroke::NONE,
            ));
            clipped.add(Shape::convex_polygon(
                vec![pt(r, 1.0, 0.0), pt(r, 0.50, 0.50), pt(r, 1.0, 1.0)],
                BLACK,
                Stroke::NONE,
            ));
            let s = (r.height() * 0.15).max(1.5);
            clipped.line_segment([r.left_top(), r.right_bottom()], Stroke::new(s, GOLD));
            clipped.line_segment([r.left_bottom(), r.right_top()], Stroke::new(s, GOLD));
        }
        "332" => {
            // Haiti
            h_stripes(&clipped, r, &[ROYAL, RED]);
            clipped.rect_filled(
                Rect::from_center_size(r.center(), egui::vec2(r.width() * 0.22, r.height() * 0.24)),
                0.0,
                WHITE,
            );
        }
        "780" => {
            // Trinidad e Tobago
            clipped.rect_filled(r, 0.0, RED);
            let s = (r.height() * 0.24).max(2.0);
            clipped.line_segment(
                [r.left_top(), r.right_bottom()],
                Stroke::new(s + 2.0, WHITE),
            );
            clipped.line_segment([r.left_top(), r.right_bottom()], Stroke::new(s, BLACK));
        }
        "328" => {
            // Guyana
            clipped.rect_filled(r, 0.0, GREEN);
            hoist_triangle(&clipped, r, 0.96, WHITE);
            hoist_triangle(&clipped, r, 0.88, YELLOW);
            hoist_triangle(&clipped, r, 0.48, BLACK);
            hoist_triangle(&clipped, r, 0.42, RED);
        }
        "740" => {
            // Suriname
            h_stripes_w(
                &clipped,
                r,
                &[
                    (GREEN, 2.0),
                    (WHITE, 1.0),
                    (RED, 4.0),
                    (WHITE, 1.0),
                    (GREEN, 2.0),
                ],
            );
            paint_star(&clipped, r.center(), r.height() * 0.16, YELLOW);
        }
        "304" => {
            // Groenlandia
            h_stripes(&clipped, r, &[WHITE, RED]);
            let c = pt(r, 0.38, 0.50);
            let rad = r.height() * 0.30;
            // Upper half red, lower half white
            let upper = clipped.with_clip_rect(subrect(r, 0.0, 0.0, 1.0, 0.5));
            upper.circle_filled(c, rad, RED);
            let lower = clipped.with_clip_rect(subrect(r, 0.0, 0.5, 1.0, 0.5));
            lower.circle_filled(c, rad, WHITE);
        }
        "238" => paint_blue_ensign(&clipped, r, &[GOLD]), // Isole Falkland

        // --- Asia & Oceania ---
        "156" => {
            // Cina
            clipped.rect_filled(r, 0.0, RED);
            paint_star(&clipped, pt(r, 0.20, 0.30), r.height() * 0.14, YELLOW);
            for (fx, fy) in [(0.34, 0.14), (0.40, 0.25), (0.40, 0.39), (0.34, 0.50)] {
                paint_star(&clipped, pt(r, fx, fy), r.height() * 0.055, YELLOW);
            }
        }
        "392" => {
            // Giappone
            clipped.rect_filled(r, 0.0, WHITE);
            clipped.circle_filled(r.center(), r.height() * 0.28, CRIMSON);
        }
        "410" => {
            // Corea del Sud
            clipped.rect_filled(r, 0.0, WHITE);
            let c = r.center();
            let rad = r.height() * 0.23;
            clipped.circle_filled(c, rad, BLUE);
            let top = clipped.with_clip_rect(subrect(r, 0.0, 0.0, 1.0, 0.5));
            top.circle_filled(c, rad, RED);
            for (fx, fy) in [(0.22, 0.24), (0.78, 0.24), (0.22, 0.76), (0.78, 0.76)] {
                clipped.rect_filled(
                    Rect::from_center_size(
                        pt(r, fx, fy),
                        egui::vec2(r.width() * 0.12, r.height() * 0.12),
                    ),
                    0.0,
                    BLACK,
                );
            }
        }
        "408" => {
            // Corea del Nord
            h_stripes_w(
                &clipped,
                r,
                &[
                    (BLUE, 1.5),
                    (WHITE, 0.5),
                    (RED, 4.0),
                    (WHITE, 0.5),
                    (BLUE, 1.5),
                ],
            );
            clipped.circle_filled(pt(r, 0.34, 0.50), r.height() * 0.18, WHITE);
            paint_star(&clipped, pt(r, 0.34, 0.50), r.height() * 0.13, RED);
        }
        "158" => {
            // Taiwan
            clipped.rect_filled(r, 0.0, RED);
            let canton = subrect(r, 0.0, 0.0, 0.50, 0.50);
            clipped.rect_filled(canton, 0.0, NAVY);
            clipped.circle_filled(canton.center(), canton.height() * 0.26, WHITE);
        }
        "356" => {
            // India
            h_stripes(&clipped, r, &[SAFFRON, WHITE, GREEN]);
            clipped.circle_stroke(r.center(), r.height() * 0.12, Stroke::new(1.2, NAVY));
        }
        "586" => {
            // Pakistan
            v_stripes_w(&clipped, r, &[(WHITE, 1.0), (DARK_GREEN, 3.0)]);
            paint_crescent(
                &clipped,
                pt(r, 0.62, 0.50),
                r.height() * 0.22,
                WHITE,
                DARK_GREEN,
            );
            paint_star(&clipped, pt(r, 0.70, 0.42), r.height() * 0.08, WHITE);
        }
        "050" => {
            // Bangladesh
            clipped.rect_filled(r, 0.0, DARK_GREEN);
            clipped.circle_filled(pt(r, 0.45, 0.50), r.height() * 0.28, RED);
        }
        "144" => {
            // Sri Lanka
            clipped.rect_filled(r, 0.0, GOLD);
            clipped.rect_filled(subrect(r, 0.05, 0.09, 0.13, 0.82), 0.0, DARK_GREEN);
            clipped.rect_filled(subrect(r, 0.18, 0.09, 0.13, 0.82), 0.0, SAFFRON);
            clipped.rect_filled(subrect(r, 0.36, 0.09, 0.59, 0.82), 0.0, MAROON);
            clipped.circle_filled(pt(r, 0.65, 0.50), r.height() * 0.16, GOLD);
        }
        "524" => {
            // Nepal
            clipped.rect_filled(r, 0.0, Color32::from_rgb(20, 26, 34));
            clipped.add(Shape::convex_polygon(
                vec![pt(r, 0.08, 0.04), pt(r, 0.78, 0.52), pt(r, 0.08, 0.52)],
                CRIMSON,
                Stroke::new(1.5, NAVY),
            ));
            clipped.add(Shape::convex_polygon(
                vec![pt(r, 0.08, 0.42), pt(r, 0.84, 0.96), pt(r, 0.08, 0.96)],
                CRIMSON,
                Stroke::new(1.5, NAVY),
            ));
            clipped.circle_filled(pt(r, 0.26, 0.76), r.height() * 0.09, WHITE);
        }
        "064" => {
            // Bhutan
            clipped.rect_filled(r, 0.0, GOLD);
            clipped.add(Shape::convex_polygon(
                vec![pt(r, 1.0, 0.0), pt(r, 1.0, 1.0), pt(r, 0.0, 1.0)],
                ORANGE,
                Stroke::NONE,
            ));
            clipped.line_segment(
                [pt(r, 0.32, 0.68), pt(r, 0.68, 0.32)],
                Stroke::new((r.height() * 0.14).max(1.5), WHITE),
            );
        }
        "004" => {
            // Afghanistan
            v_stripes(&clipped, r, &[BLACK, RED, DARK_GREEN]);
            clipped.circle_filled(r.center(), r.height() * 0.12, WHITE);
        }
        "360" => h_stripes(&clipped, r, &[RED, WHITE]), // Indonesia
        "704" => {
            // Vietnam
            clipped.rect_filled(r, 0.0, RED);
            paint_star(&clipped, r.center(), r.height() * 0.25, YELLOW);
        }
        "764" => h_stripes_w(
            &clipped,
            r,
            &[
                (RED, 1.0),
                (WHITE, 1.0),
                (NAVY, 2.0),
                (WHITE, 1.0),
                (RED, 1.0),
            ],
        ), // Thailandia
        "458" => {
            // Malesia
            h_stripes(
                &clipped,
                r,
                &[RED, WHITE, RED, WHITE, RED, WHITE, RED, WHITE, RED, WHITE],
            );
            let canton = subrect(r, 0.0, 0.0, 0.48, 0.55);
            clipped.rect_filled(canton, 0.0, NAVY);
            paint_crescent(
                &clipped,
                pt(r, 0.19, 0.27),
                canton.height() * 0.32,
                GOLD,
                NAVY,
            );
            paint_star(&clipped, pt(r, 0.31, 0.27), canton.height() * 0.16, GOLD);
        }
        "608" => {
            // Filippine
            h_stripes(&clipped, r, &[ROYAL, RED]);
            hoist_triangle(&clipped, r, 0.46, WHITE);
            clipped.circle_filled(pt(r, 0.16, 0.50), r.height() * 0.12, GOLD);
        }
        "104" => {
            // Myanmar
            h_stripes(&clipped, r, &[YELLOW, LIGHT_GREEN, RED]);
            paint_star(&clipped, r.center(), r.height() * 0.24, WHITE);
        }
        "116" => {
            // Cambogia
            h_stripes_w(&clipped, r, &[(ROYAL, 1.0), (RED, 2.0), (ROYAL, 1.0)]);
            clipped.rect_filled(
                Rect::from_center_size(r.center(), egui::vec2(r.width() * 0.28, r.height() * 0.22)),
                0.0,
                WHITE,
            );
        }
        "418" => {
            // Laos
            h_stripes_w(&clipped, r, &[(RED, 1.0), (NAVY, 2.0), (RED, 1.0)]);
            clipped.circle_filled(r.center(), r.height() * 0.20, WHITE);
        }
        "096" => {
            // Brunei
            clipped.rect_filled(r, 0.0, YELLOW);
            let s = (r.height() * 0.14).max(1.5);
            clipped.line_segment([pt(r, 0.0, 0.25), pt(r, 1.0, 0.70)], Stroke::new(s, WHITE));
            clipped.line_segment([pt(r, 0.0, 0.40), pt(r, 1.0, 0.85)], Stroke::new(s, BLACK));
            clipped.circle_filled(r.center(), r.height() * 0.14, RED);
        }
        "626" => {
            // Timor Est
            clipped.rect_filled(r, 0.0, RED);
            hoist_triangle(&clipped, r, 0.52, YELLOW);
            hoist_triangle(&clipped, r, 0.36, BLACK);
            paint_star(&clipped, pt(r, 0.13, 0.50), r.height() * 0.11, WHITE);
        }
        "496" => {
            // Mongolia
            v_stripes(&clipped, r, &[RED, BLUE, RED]);
            clipped.circle_filled(pt(r, 0.17, 0.50), r.height() * 0.12, GOLD);
        }
        "398" => {
            // Kazakistan
            clipped.rect_filled(r, 0.0, TEAL);
            clipped.circle_filled(pt(r, 0.52, 0.46), r.height() * 0.16, GOLD);
            clipped.rect_filled(subrect(r, 0.04, 0.10, 0.07, 0.80), 0.0, GOLD);
        }
        "860" => {
            // Uzbekistan (sky/white/green with thin red fimbriations + crescent & stars)
            h_stripes_w(
                &clipped,
                r,
                &[
                    (SKY, 4.0),
                    (RED, 0.5),
                    (WHITE, 4.0),
                    (RED, 0.5),
                    (LIGHT_GREEN, 4.0),
                ],
            );
            paint_crescent(&clipped, pt(r, 0.13, 0.16), r.height() * 0.095, WHITE, SKY);
            for (fx, fy) in [(0.22, 0.12), (0.28, 0.12), (0.25, 0.21), (0.31, 0.21)] {
                clipped.circle_filled(pt(r, fx, fy), (r.height() * 0.024).max(0.7), WHITE);
            }
        }
        "795" => {
            // Turkmenistan
            clipped.rect_filled(r, 0.0, GREEN);
            clipped.rect_filled(subrect(r, 0.14, 0.0, 0.15, 1.0), 0.0, CRIMSON);
            paint_crescent(&clipped, pt(r, 0.44, 0.32), r.height() * 0.12, WHITE, GREEN);
        }
        "417" => {
            // Kirghizistan
            clipped.rect_filled(r, 0.0, RED);
            clipped.circle_filled(r.center(), r.height() * 0.22, YELLOW);
            clipped.circle_stroke(r.center(), r.height() * 0.13, Stroke::new(1.0, RED));
        }
        "762" => {
            // Tagikistan
            h_stripes_w(&clipped, r, &[(RED, 2.0), (WHITE, 3.0), (GREEN, 2.0)]);
            clipped.circle_filled(r.center(), r.height() * 0.10, GOLD);
        }
        "036" => {
            // Australia (Commonwealth Star below Union Jack + 5 white Southern Cross stars)
            clipped.rect_filled(r, 0.0, NAVY);
            paint_union_jack(&clipped, subrect(r, 0.0, 0.0, 0.50, 0.50));
            paint_star(&clipped, pt(r, 0.25, 0.74), r.height() * 0.13, WHITE);
            for (fx, fy, rad) in [
                (0.74, 0.22, 0.075),
                (0.64, 0.46, 0.07),
                (0.84, 0.42, 0.07),
                (0.74, 0.78, 0.075),
                (0.79, 0.56, 0.048),
            ] {
                paint_star(&clipped, pt(r, fx, fy), r.height() * rad, WHITE);
            }
        }
        "554" => {
            // Nuova Zelanda (4 red stars with white borders, no Commonwealth Star)
            clipped.rect_filled(r, 0.0, NAVY);
            paint_union_jack(&clipped, subrect(r, 0.0, 0.0, 0.50, 0.50));
            for (fx, fy) in [(0.74, 0.22), (0.64, 0.48), (0.85, 0.43), (0.74, 0.78)] {
                paint_star(&clipped, pt(r, fx, fy), r.height() * 0.095, WHITE);
                paint_star(&clipped, pt(r, fx, fy), r.height() * 0.068, RED);
            }
        }
        "598" => {
            // Papua Nuova Guinea
            clipped.rect_filled(r, 0.0, BLACK);
            clipped.add(Shape::convex_polygon(
                vec![pt(r, 0.0, 0.0), pt(r, 1.0, 0.0), pt(r, 1.0, 1.0)],
                RED,
                Stroke::NONE,
            ));
            clipped.circle_filled(pt(r, 0.72, 0.30), r.height() * 0.14, GOLD);
            paint_star(&clipped, pt(r, 0.26, 0.72), r.height() * 0.10, WHITE);
        }
        "242" => {
            // Figi
            clipped.rect_filled(r, 0.0, SKY);
            paint_union_jack(&clipped, subrect(r, 0.0, 0.0, 0.50, 0.50));
            paint_shield(&clipped, r, 0.75, 0.55, 0.16, 0.34, WHITE, RED);
        }
        "090" => {
            // Isole Salomone
            clipped.rect_filled(r, 0.0, ROYAL);
            clipped.add(Shape::convex_polygon(
                vec![pt(r, 1.0, 0.0), pt(r, 1.0, 1.0), pt(r, 0.0, 1.0)],
                GREEN,
                Stroke::NONE,
            ));
            clipped.line_segment(
                [r.left_bottom(), r.right_top()],
                Stroke::new((r.height() * 0.12).max(1.5), GOLD),
            );
            paint_star(&clipped, pt(r, 0.18, 0.24), r.height() * 0.08, WHITE);
        }
        "548" => {
            // Vanuatu
            h_stripes(&clipped, r, &[RED, GREEN]);
            hoist_triangle(&clipped, r, 0.45, BLACK);
            clipped.line_segment(
                [pt(r, 0.0, 0.50), pt(r, 1.0, 0.50)],
                Stroke::new((r.height() * 0.14).max(1.5), BLACK),
            );
            clipped.line_segment(
                [pt(r, 0.38, 0.50), pt(r, 1.0, 0.50)],
                Stroke::new((r.height() * 0.06).max(1.0), GOLD),
            );
        }
        "540" => {
            // Nuova Caledonia (Kanaky)
            h_stripes(&clipped, r, &[BLUE, RED, GREEN]);
            clipped.circle_filled(pt(r, 0.35, 0.50), r.height() * 0.25, YELLOW);
            clipped.line_segment(
                [pt(r, 0.35, 0.30), pt(r, 0.35, 0.70)],
                Stroke::new(1.2, BLACK),
            );
        }
        "260" => {
            // Terre Australi Francesi
            clipped.rect_filled(r, 0.0, NAVY);
            v_stripes(
                &clipped,
                subrect(r, 0.0, 0.0, 0.40, 0.40),
                &[ROYAL, WHITE, RED],
            );
            paint_star(&clipped, pt(r, 0.72, 0.62), r.height() * 0.14, WHITE);
        }

        // --- Middle East & North Africa ---
        "792" => {
            // Turchia
            clipped.rect_filled(r, 0.0, RED);
            paint_crescent(&clipped, pt(r, 0.42, 0.50), r.height() * 0.24, WHITE, RED);
            paint_star(&clipped, pt(r, 0.62, 0.50), r.height() * 0.11, WHITE);
        }
        "364" => {
            // Iran
            h_stripes(&clipped, r, &[GREEN, WHITE, RED]);
            clipped.circle_filled(r.center(), r.height() * 0.10, RED);
        }
        "368" => {
            // Iraq
            h_stripes(&clipped, r, &[RED, WHITE, BLACK]);
            clipped.rect_filled(
                Rect::from_center_size(r.center(), egui::vec2(r.width() * 0.32, r.height() * 0.10)),
                0.0,
                DARK_GREEN,
            );
        }
        "760" => {
            // Siria (2025/2026 green-white-black tricolor with 3 crimson stars)
            h_stripes(&clipped, r, &[DARK_GREEN, WHITE, BLACK]);
            for fx in [0.31, 0.50, 0.69] {
                paint_star(&clipped, pt(r, fx, 0.50), r.height() * 0.085, RED);
            }
        }
        "682" => {
            // Arabia Saudita
            clipped.rect_filled(r, 0.0, DARK_GREEN);
            clipped.rect_filled(
                Rect::from_center_size(
                    pt(r, 0.50, 0.42),
                    egui::vec2(r.width() * 0.56, r.height() * 0.14),
                ),
                0.0,
                WHITE,
            );
            clipped.line_segment(
                [pt(r, 0.25, 0.68), pt(r, 0.75, 0.68)],
                Stroke::new((r.height() * 0.07).max(1.0), WHITE),
            );
        }
        "784" => {
            // Emirati Arabi Uniti
            h_stripes(&clipped, r, &[GREEN, WHITE, BLACK]);
            clipped.rect_filled(subrect(r, 0.0, 0.0, 0.26, 1.0), 0.0, RED);
        }
        "634" => {
            // Qatar (maroon with classic serrated white hoist edge)
            clipped.rect_filled(r, 0.0, MAROON);
            clipped.rect_filled(subrect(r, 0.0, 0.0, 0.26, 1.0), 0.0, WHITE);
            let teeth = 7usize;
            for i in 0..teeth {
                let y0 = i as f32 / teeth as f32;
                let y1 = (i + 1) as f32 / teeth as f32;
                let ym = (y0 + y1) * 0.5;
                clipped.add(Shape::convex_polygon(
                    vec![pt(r, 0.26, y0), pt(r, 0.35, ym), pt(r, 0.26, y1)],
                    WHITE,
                    Stroke::NONE,
                ));
            }
        }
        "414" => {
            // Kuwait
            h_stripes(&clipped, r, &[GREEN, WHITE, RED]);
            clipped.add(Shape::convex_polygon(
                vec![
                    pt(r, 0.0, 0.0),
                    pt(r, 0.28, 0.33),
                    pt(r, 0.28, 0.67),
                    pt(r, 0.0, 1.0),
                ],
                BLACK,
                Stroke::NONE,
            ));
        }
        "512" => {
            // Oman
            h_stripes(&clipped, r, &[WHITE, RED, GREEN]);
            clipped.rect_filled(subrect(r, 0.0, 0.0, 0.28, 1.0), 0.0, RED);
            clipped.circle_filled(pt(r, 0.14, 0.22), r.height() * 0.09, WHITE);
        }
        "887" => h_stripes(&clipped, r, &[RED, WHITE, BLACK]), // Yemen
        "400" => {
            // Giordania
            h_stripes(&clipped, r, &[BLACK, WHITE, GREEN]);
            hoist_triangle(&clipped, r, 0.46, RED);
            paint_star(&clipped, pt(r, 0.16, 0.50), r.height() * 0.08, WHITE);
        }
        "275" => {
            // Palestina
            h_stripes(&clipped, r, &[BLACK, WHITE, GREEN]);
            hoist_triangle(&clipped, r, 0.44, RED);
        }
        "376" => {
            // Israele
            clipped.rect_filled(r, 0.0, WHITE);
            clipped.rect_filled(subrect(r, 0.0, 0.10, 1.0, 0.14), 0.0, BLUE);
            clipped.rect_filled(subrect(r, 0.0, 0.76, 1.0, 0.14), 0.0, BLUE);
            let s = r.height() * 0.22;
            let c = r.center();
            clipped.add(Shape::closed_line(
                vec![
                    Pos2::new(c.x, c.y - s),
                    Pos2::new(c.x + s * 0.86, c.y + s * 0.5),
                    Pos2::new(c.x - s * 0.86, c.y + s * 0.5),
                ],
                Stroke::new(1.1, BLUE),
            ));
            clipped.add(Shape::closed_line(
                vec![
                    Pos2::new(c.x, c.y + s),
                    Pos2::new(c.x + s * 0.86, c.y - s * 0.5),
                    Pos2::new(c.x - s * 0.86, c.y - s * 0.5),
                ],
                Stroke::new(1.1, BLUE),
            ));
        }
        "422" => {
            // Libano
            h_stripes_w(&clipped, r, &[(RED, 1.0), (WHITE, 2.0), (RED, 1.0)]);
            clipped.add(Shape::convex_polygon(
                vec![pt(r, 0.50, 0.30), pt(r, 0.60, 0.68), pt(r, 0.40, 0.68)],
                GREEN,
                Stroke::NONE,
            ));
        }
        "818" => {
            // Egitto
            h_stripes(&clipped, r, &[RED, WHITE, BLACK]);
            clipped.circle_filled(r.center(), r.height() * 0.10, GOLD);
        }
        "434" => {
            // Libia
            h_stripes_w(&clipped, r, &[(RED, 1.0), (BLACK, 2.0), (GREEN, 1.0)]);
            paint_crescent(&clipped, pt(r, 0.48, 0.50), r.height() * 0.14, WHITE, BLACK);
            paint_star(&clipped, pt(r, 0.56, 0.50), r.height() * 0.06, WHITE);
        }
        "788" => {
            // Tunisia
            clipped.rect_filled(r, 0.0, RED);
            clipped.circle_filled(r.center(), r.height() * 0.26, WHITE);
            paint_crescent(&clipped, pt(r, 0.49, 0.50), r.height() * 0.15, RED, WHITE);
            paint_star(&clipped, pt(r, 0.55, 0.50), r.height() * 0.07, RED);
        }
        "012" => {
            // Algeria
            v_stripes(&clipped, r, &[DARK_GREEN, WHITE]);
            paint_crescent(&clipped, pt(r, 0.49, 0.50), r.height() * 0.22, RED, WHITE);
            paint_star(&clipped, pt(r, 0.56, 0.50), r.height() * 0.09, RED);
        }
        "504" => {
            // Marocco
            clipped.rect_filled(r, 0.0, CRIMSON);
            paint_star(&clipped, r.center(), r.height() * 0.22, DARK_GREEN);
        }
        "732" => {
            // Sahara Occidentale
            h_stripes(&clipped, r, &[BLACK, WHITE, GREEN]);
            hoist_triangle(&clipped, r, 0.40, RED);
            paint_crescent(&clipped, pt(r, 0.54, 0.50), r.height() * 0.11, RED, WHITE);
        }
        "478" => {
            // Mauritania
            h_stripes_w(&clipped, r, &[(RED, 1.0), (DARK_GREEN, 4.0), (RED, 1.0)]);
            paint_crescent(
                &clipped,
                pt(r, 0.50, 0.54),
                r.height() * 0.16,
                GOLD,
                DARK_GREEN,
            );
            paint_star(&clipped, pt(r, 0.50, 0.40), r.height() * 0.07, GOLD);
        }

        // --- Sub-Saharan Africa ---
        "710" => {
            // Sudafrica
            h_stripes(&clipped, r, &[RED, BLUE]);
            clipped.line_segment(
                [pt(r, 0.0, 0.50), pt(r, 1.0, 0.50)],
                Stroke::new((r.height() * 0.34).max(2.5), WHITE),
            );
            clipped.line_segment(
                [pt(r, 0.0, 0.50), pt(r, 1.0, 0.50)],
                Stroke::new((r.height() * 0.22).max(1.8), DARK_GREEN),
            );
            hoist_triangle(&clipped, r, 0.48, DARK_GREEN);
            hoist_triangle(&clipped, r, 0.36, GOLD);
            hoist_triangle(&clipped, r, 0.29, BLACK);
        }
        "566" => v_stripes(&clipped, r, &[GREEN, WHITE, GREEN]), // Nigeria
        "231" => {
            // Etiopia
            h_stripes(&clipped, r, &[GREEN, YELLOW, RED]);
            clipped.circle_filled(r.center(), r.height() * 0.20, ROYAL);
            paint_star(&clipped, r.center(), r.height() * 0.12, YELLOW);
        }
        "404" => {
            // Kenya
            h_stripes_w(
                &clipped,
                r,
                &[
                    (BLACK, 3.0),
                    (WHITE, 0.6),
                    (CRIMSON, 3.0),
                    (WHITE, 0.6),
                    (DARK_GREEN, 3.0),
                ],
            );
            clipped.add(Shape::ellipse_filled(
                r.center(),
                egui::vec2(r.width() * 0.10, r.height() * 0.26),
                CRIMSON,
            ));
        }
        "834" => {
            // Tanzania
            clipped.rect_filled(r, 0.0, GREEN);
            clipped.add(Shape::convex_polygon(
                vec![pt(r, 1.0, 0.0), pt(r, 1.0, 1.0), pt(r, 0.0, 1.0)],
                SKY,
                Stroke::NONE,
            ));
            let s = (r.height() * 0.24).max(2.0);
            clipped.line_segment(
                [r.left_bottom(), r.right_top()],
                Stroke::new(s + 2.5, YELLOW),
            );
            clipped.line_segment([r.left_bottom(), r.right_top()], Stroke::new(s, BLACK));
        }
        "180" => {
            // RD del Congo
            clipped.rect_filled(r, 0.0, SKY);
            let s = (r.height() * 0.20).max(1.8);
            clipped.line_segment(
                [r.left_bottom(), r.right_top()],
                Stroke::new(s + 2.2, YELLOW),
            );
            clipped.line_segment([r.left_bottom(), r.right_top()], Stroke::new(s, RED));
            paint_star(&clipped, pt(r, 0.18, 0.24), r.height() * 0.13, YELLOW);
        }
        "178" => {
            // Rep. del Congo
            clipped.rect_filled(r, 0.0, GREEN);
            clipped.add(Shape::convex_polygon(
                vec![pt(r, 1.0, 0.0), pt(r, 1.0, 1.0), pt(r, 0.0, 1.0)],
                RED,
                Stroke::NONE,
            ));
            clipped.line_segment(
                [r.left_bottom(), r.right_top()],
                Stroke::new((r.height() * 0.28).max(2.0), YELLOW),
            );
        }
        "024" => {
            // Angola
            h_stripes(&clipped, r, &[RED, BLACK]);
            clipped.circle_stroke(r.center(), r.height() * 0.18, Stroke::new(1.5, GOLD));
        }
        "508" => {
            // Mozambico
            h_stripes_w(
                &clipped,
                r,
                &[
                    (TEAL, 3.0),
                    (WHITE, 0.6),
                    (BLACK, 3.0),
                    (WHITE, 0.6),
                    (YELLOW, 3.0),
                ],
            );
            hoist_triangle(&clipped, r, 0.42, RED);
            paint_star(&clipped, pt(r, 0.15, 0.50), r.height() * 0.11, YELLOW);
        }
        "288" => {
            // Ghana
            h_stripes(&clipped, r, &[RED, YELLOW, GREEN]);
            paint_star(&clipped, r.center(), r.height() * 0.14, BLACK);
        }
        "384" => v_stripes(&clipped, r, &[ORANGE, WHITE, GREEN]), // Costa d'Avorio
        "686" => {
            // Senegal
            v_stripes(&clipped, r, &[GREEN, YELLOW, RED]);
            paint_star(&clipped, r.center(), r.height() * 0.14, GREEN);
        }
        "450" => {
            // Madagascar
            h_stripes(&clipped, r, &[RED, GREEN]);
            clipped.rect_filled(subrect(r, 0.0, 0.0, 0.34, 1.0), 0.0, WHITE);
        }
        "516" => {
            // Namibia
            clipped.rect_filled(r, 0.0, ROYAL);
            clipped.add(Shape::convex_polygon(
                vec![pt(r, 1.0, 0.0), pt(r, 1.0, 1.0), pt(r, 0.0, 1.0)],
                GREEN,
                Stroke::NONE,
            ));
            let s = (r.height() * 0.22).max(1.8);
            clipped.line_segment(
                [r.left_bottom(), r.right_top()],
                Stroke::new(s + 2.2, WHITE),
            );
            clipped.line_segment([r.left_bottom(), r.right_top()], Stroke::new(s, RED));
            clipped.circle_filled(pt(r, 0.18, 0.24), r.height() * 0.11, YELLOW);
        }
        "072" => h_stripes_w(
            &clipped,
            r,
            &[
                (SKY, 4.0),
                (WHITE, 0.8),
                (BLACK, 2.4),
                (WHITE, 0.8),
                (SKY, 4.0),
            ],
        ), // Botswana
        "716" => {
            // Zimbabwe
            h_stripes(
                &clipped,
                r,
                &[GREEN, YELLOW, RED, BLACK, RED, YELLOW, GREEN],
            );
            hoist_triangle(&clipped, r, 0.42, WHITE);
            paint_star(&clipped, pt(r, 0.15, 0.50), r.height() * 0.10, RED);
        }
        "894" => {
            // Zambia
            clipped.rect_filled(r, 0.0, DARK_GREEN);
            v_stripes(
                &clipped,
                subrect(r, 0.68, 0.45, 0.32, 0.55),
                &[RED, BLACK, ORANGE],
            );
            clipped.circle_filled(pt(r, 0.84, 0.26), r.height() * 0.09, ORANGE);
        }
        "706" => {
            // Somalia
            clipped.rect_filled(r, 0.0, SKY);
            paint_star(&clipped, r.center(), r.height() * 0.24, WHITE);
        }
        "466" => v_stripes(&clipped, r, &[GREEN, YELLOW, RED]), // Mali
        "562" => {
            // Niger
            h_stripes(&clipped, r, &[ORANGE, WHITE, GREEN]);
            clipped.circle_filled(r.center(), r.height() * 0.12, ORANGE);
        }
        "148" => v_stripes(&clipped, r, &[NAVY, YELLOW, RED]), // Ciad
        "120" => {
            // Camerun
            v_stripes(&clipped, r, &[GREEN, RED, YELLOW]);
            paint_star(&clipped, r.center(), r.height() * 0.14, YELLOW);
        }
        "729" => {
            // Sudan
            h_stripes(&clipped, r, &[RED, WHITE, BLACK]);
            hoist_triangle(&clipped, r, 0.42, DARK_GREEN);
        }
        "728" => {
            // Sudan del Sud
            h_stripes_w(
                &clipped,
                r,
                &[
                    (BLACK, 3.0),
                    (WHITE, 0.5),
                    (RED, 3.0),
                    (WHITE, 0.5),
                    (GREEN, 3.0),
                ],
            );
            hoist_triangle(&clipped, r, 0.44, ROYAL);
            paint_star(&clipped, pt(r, 0.15, 0.50), r.height() * 0.11, YELLOW);
        }
        "800" => {
            // Uganda
            h_stripes(&clipped, r, &[BLACK, YELLOW, RED, BLACK, YELLOW, RED]);
            clipped.circle_filled(r.center(), r.height() * 0.16, WHITE);
        }
        "646" => {
            // Ruanda
            h_stripes_w(&clipped, r, &[(SKY, 2.0), (YELLOW, 1.0), (GREEN, 1.0)]);
            clipped.circle_filled(pt(r, 0.82, 0.24), r.height() * 0.11, GOLD);
        }
        "108" => {
            // Burundi
            clipped.rect_filled(r, 0.0, GREEN);
            clipped.add(Shape::convex_polygon(
                vec![pt(r, 0.0, 0.0), pt(r, 1.0, 0.0), pt(r, 0.50, 0.50)],
                RED,
                Stroke::NONE,
            ));
            clipped.add(Shape::convex_polygon(
                vec![pt(r, 0.0, 1.0), pt(r, 1.0, 1.0), pt(r, 0.50, 0.50)],
                RED,
                Stroke::NONE,
            ));
            let s = (r.height() * 0.12).max(1.2);
            clipped.line_segment([r.left_top(), r.right_bottom()], Stroke::new(s, WHITE));
            clipped.line_segment([r.left_bottom(), r.right_top()], Stroke::new(s, WHITE));
            clipped.circle_filled(r.center(), r.height() * 0.22, WHITE);
            paint_star(&clipped, r.center(), r.height() * 0.10, RED);
        }
        "454" => {
            // Malawi
            h_stripes(&clipped, r, &[BLACK, RED, GREEN]);
            clipped.circle_filled(pt(r, 0.50, 0.28), r.height() * 0.12, RED);
        }
        "426" => {
            // Lesotho
            h_stripes(&clipped, r, &[ROYAL, WHITE, GREEN]);
            clipped.circle_filled(r.center(), r.height() * 0.10, BLACK);
        }
        "748" => {
            // Eswatini
            h_stripes_w(
                &clipped,
                r,
                &[
                    (ROYAL, 2.0),
                    (YELLOW, 0.6),
                    (CRIMSON, 4.0),
                    (YELLOW, 0.6),
                    (ROYAL, 2.0),
                ],
            );
            clipped.add(Shape::ellipse_filled(
                r.center(),
                egui::vec2(r.width() * 0.18, r.height() * 0.13),
                BLACK,
            ));
        }
        "204" => {
            // Benin
            h_stripes(&clipped, r, &[YELLOW, RED]);
            clipped.rect_filled(subrect(r, 0.0, 0.0, 0.38, 1.0), 0.0, GREEN);
        }
        "768" => {
            // Togo
            h_stripes(&clipped, r, &[GREEN, YELLOW, GREEN, YELLOW, GREEN]);
            let canton = subrect(r, 0.0, 0.0, 0.38, 0.60);
            clipped.rect_filled(canton, 0.0, RED);
            paint_star(&clipped, canton.center(), canton.height() * 0.26, WHITE);
        }
        "854" => {
            // Burkina Faso
            h_stripes(&clipped, r, &[RED, GREEN]);
            paint_star(&clipped, r.center(), r.height() * 0.16, YELLOW);
        }
        "324" => v_stripes(&clipped, r, &[RED, YELLOW, GREEN]), // Guinea
        "624" => {
            // Guinea-Bissau
            h_stripes(&clipped, r, &[YELLOW, GREEN]);
            let hoist = subrect(r, 0.0, 0.0, 0.36, 1.0);
            clipped.rect_filled(hoist, 0.0, RED);
            paint_star(&clipped, hoist.center(), r.height() * 0.14, BLACK);
        }
        "270" => h_stripes_w(
            &clipped,
            r,
            &[
                (RED, 3.0),
                (WHITE, 0.6),
                (ROYAL, 2.2),
                (WHITE, 0.6),
                (GREEN, 3.0),
            ],
        ), // Gambia
        "694" => h_stripes(&clipped, r, &[LIGHT_GREEN, WHITE, BLUE]), // Sierra Leone
        "430" => {
            // Liberia
            h_stripes(
                &clipped,
                r,
                &[RED, WHITE, RED, WHITE, RED, WHITE, RED, WHITE, RED],
            );
            let canton = subrect(r, 0.0, 0.0, 0.38, 0.50);
            clipped.rect_filled(canton, 0.0, NAVY);
            paint_star(&clipped, canton.center(), canton.height() * 0.28, WHITE);
        }
        "266" => h_stripes(&clipped, r, &[GREEN, YELLOW, BLUE]), // Gabon
        "226" => {
            // Guinea Equatoriale
            h_stripes(&clipped, r, &[GREEN, WHITE, RED]);
            hoist_triangle(&clipped, r, 0.34, BLUE);
        }
        "140" => {
            // Rep. Centrafricana
            h_stripes(&clipped, r, &[ROYAL, WHITE, GREEN, YELLOW]);
            clipped.rect_filled(subrect(r, 0.42, 0.0, 0.16, 1.0), 0.0, RED);
            paint_star(&clipped, pt(r, 0.16, 0.14), r.height() * 0.09, YELLOW);
        }
        "232" => {
            // Eritrea
            h_stripes(&clipped, r, &[GREEN, BLUE]);
            hoist_triangle(&clipped, r, 0.96, RED);
            clipped.circle_filled(pt(r, 0.24, 0.50), r.height() * 0.14, GOLD);
        }
        "262" => {
            // Gibuti
            h_stripes(&clipped, r, &[SKY, LIGHT_GREEN]);
            hoist_triangle(&clipped, r, 0.44, WHITE);
            paint_star(&clipped, pt(r, 0.15, 0.50), r.height() * 0.11, RED);
        }
        _ => {
            // Deterministic fallback should never trigger for any of the 173 known ISOs.
            h_stripes(&clipped, r, &[BLUE, WHITE, GOLD]);
        }
    }

    // Unified HOI4 War Room painterly waving-cloth shading across ALL 173 flags:
    // 14 smooth sinusoidal fabric-fold bands (warm studio key light on crests,
    // deep umber-slate shadows in troughs) + subtle oil-canvas edge vignette so
    // every single flag matches the exact aesthetic of our HOI4 oil portraits!
    const FOLDS: usize = 14;
    let fold_w = 1.0 / FOLDS as f32;
    for i in 0..FOLDS {
        let t = (i as f32 + 0.5) * fold_w;
        // Two gentle cloth ripples across the flag banner
        let wave = (t * TAU * 1.45 - 0.55).sin();
        let band = subrect(r, i as f32 * fold_w, 0.0, fold_w + 0.008, 1.0);
        if wave > 0.0 {
            let alpha = (wave * 34.0).round().clamp(0.0, 38.0) as u8;
            clipped.rect_filled(
                band,
                0.0,
                Color32::from_rgba_unmultiplied(255, 246, 224, alpha),
            );
        } else {
            let alpha = (-wave * 46.0).round().clamp(0.0, 52.0) as u8;
            clipped.rect_filled(
                band,
                0.0,
                Color32::from_rgba_unmultiplied(16, 12, 10, alpha),
            );
        }
    }
    // Warm top studio key sheen + deep lower cloth shadow + painterly edge patina
    clipped.rect_filled(
        subrect(r, 0.0, 0.0, 1.0, 0.18),
        0.0,
        Color32::from_rgba_unmultiplied(252, 240, 214, 24),
    );
    clipped.rect_filled(
        subrect(r, 0.0, 0.78, 1.0, 0.22),
        0.0,
        Color32::from_rgba_unmultiplied(18, 14, 10, 42),
    );
    clipped.rect_filled(
        subrect(r, 0.0, 0.0, 0.08, 1.0),
        0.0,
        Color32::from_rgba_unmultiplied(14, 10, 8, 28),
    );

    // Classic HOI4 double bevel frame: antique brass inner trim + crisp dark outer edge.
    painter.rect_stroke(
        rect.shrink(1.0),
        CornerRadius::same(1),
        Stroke::new(0.85, Color32::from_rgba_unmultiplied(218, 192, 134, 86)),
        StrokeKind::Inside,
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(2),
        Stroke::new(1.2, Color32::from_rgba_unmultiplied(12, 12, 14, 232)),
        StrokeKind::Inside,
    );
}

/// Returns true if `iso_num` has a dedicated vexillological design in `paint_flag`.
#[cfg(test)]
pub fn has_explicit_flag(iso_num: &str) -> bool {
    EXPLICIT_FLAG_ISOS.contains(&iso_num)
}

#[cfg(test)]
const EXPLICIT_FLAG_ISOS: &[&str] = &[
    "004", "008", "012", "024", "031", "032", "036", "040", "044", "050", "051", "056", "064",
    "068", "070", "072", "076", "084", "090", "096", "100", "104", "108", "112", "116", "120",
    "124", "140", "144", "148", "152", "156", "158", "170", "178", "180", "188", "191", "192",
    "196", "203", "204", "208", "214", "218", "222", "226", "231", "232", "233", "238", "242",
    "246", "250", "260", "262", "266", "268", "270", "275", "276", "288", "300", "304", "320",
    "324", "328", "332", "340", "348", "352", "356", "360", "364", "368", "372", "376", "380",
    "384", "388", "392", "398", "400", "404", "408", "410", "414", "417", "418", "422", "426",
    "428", "430", "434", "440", "442", "450", "454", "458", "466", "478", "484", "496", "498",
    "499", "504", "508", "512", "516", "524", "528", "540", "548", "554", "558", "562", "566",
    "578", "586", "591", "598", "600", "604", "608", "616", "620", "624", "626", "630", "634",
    "642", "643", "646", "682", "686", "688", "694", "703", "704", "705", "706", "710", "716",
    "724", "728", "729", "732", "740", "748", "752", "756", "760", "762", "764", "768", "780",
    "784", "788", "792", "795", "800", "804", "807", "818", "826", "834", "840", "854", "858",
    "860", "862", "887", "894",
];

// --- Geometric drawing primitives ---

fn pt(r: Rect, fx: f32, fy: f32) -> Pos2 {
    Pos2::new(r.left() + r.width() * fx, r.top() + r.height() * fy)
}

fn subrect(r: Rect, fx: f32, fy: f32, fw: f32, fh: f32) -> Rect {
    Rect::from_min_size(pt(r, fx, fy), egui::vec2(r.width() * fw, r.height() * fh))
}

fn h_stripes(painter: &egui::Painter, r: Rect, colors: &[Color32]) {
    let n = colors.len() as f32;
    for (i, &color) in colors.iter().enumerate() {
        let y0 = r.top() + r.height() * (i as f32 / n);
        let y1 = r.top() + r.height() * ((i + 1) as f32 / n);
        painter.rect_filled(
            Rect::from_min_max(Pos2::new(r.left(), y0), Pos2::new(r.right(), y1)),
            0.0,
            color,
        );
    }
}

fn h_stripes_w(painter: &egui::Painter, r: Rect, bands: &[(Color32, f32)]) {
    let total: f32 = bands.iter().map(|(_, w)| *w).sum();
    let mut y = r.top();
    for &(color, w) in bands {
        let h = r.height() * (w / total);
        painter.rect_filled(
            Rect::from_min_max(Pos2::new(r.left(), y), Pos2::new(r.right(), y + h + 0.25)),
            0.0,
            color,
        );
        y += h;
    }
}

fn v_stripes(painter: &egui::Painter, r: Rect, colors: &[Color32]) {
    let n = colors.len() as f32;
    for (i, &color) in colors.iter().enumerate() {
        let x0 = r.left() + r.width() * (i as f32 / n);
        let x1 = r.left() + r.width() * ((i + 1) as f32 / n);
        painter.rect_filled(
            Rect::from_min_max(Pos2::new(x0, r.top()), Pos2::new(x1, r.bottom())),
            0.0,
            color,
        );
    }
}

fn v_stripes_w(painter: &egui::Painter, r: Rect, bands: &[(Color32, f32)]) {
    let total: f32 = bands.iter().map(|(_, w)| *w).sum();
    let mut x = r.left();
    for &(color, w) in bands {
        let bw = r.width() * (w / total);
        painter.rect_filled(
            Rect::from_min_max(Pos2::new(x, r.top()), Pos2::new(x + bw + 0.25, r.bottom())),
            0.0,
            color,
        );
        x += bw;
    }
}

fn hoist_triangle(painter: &egui::Painter, r: Rect, apex_x: f32, color: Color32) {
    painter.add(Shape::convex_polygon(
        vec![r.left_top(), pt(r, apex_x, 0.50), r.left_bottom()],
        color,
        Stroke::NONE,
    ));
}

fn nordic_cross(
    painter: &egui::Painter,
    r: Rect,
    bg: Color32,
    cross: Color32,
    fimbriation: Option<Color32>,
) {
    painter.rect_filled(r, 0.0, bg);
    let cx = r.left() + r.width() * 0.36;
    let cy = r.center().y;
    if let Some(fim) = fimbriation {
        let w = r.height() * 0.26;
        painter.rect_filled(
            Rect::from_center_size(Pos2::new(cx, cy), egui::vec2(w, r.height())),
            0.0,
            fim,
        );
        painter.rect_filled(
            Rect::from_center_size(Pos2::new(r.center().x, cy), egui::vec2(r.width(), w)),
            0.0,
            fim,
        );
    }
    let w = r.height() * 0.16;
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(cx, cy), egui::vec2(w, r.height())),
        0.0,
        cross,
    );
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(r.center().x, cy), egui::vec2(r.width(), w)),
        0.0,
        cross,
    );
}

fn paint_union_jack(painter: &egui::Painter, r: Rect) {
    painter.rect_filled(r, 0.0, NAVY);
    let diag_w = (r.height() * 0.16).max(1.5);
    let diag_r = (r.height() * 0.075).max(1.0);
    painter.line_segment([r.left_top(), r.right_bottom()], Stroke::new(diag_w, WHITE));
    painter.line_segment([r.left_bottom(), r.right_top()], Stroke::new(diag_w, WHITE));
    painter.line_segment([r.left_top(), r.right_bottom()], Stroke::new(diag_r, RED));
    painter.line_segment([r.left_bottom(), r.right_top()], Stroke::new(diag_r, RED));
    let cross_w = r.height() * 0.28;
    let cross_r = r.height() * 0.17;
    painter.rect_filled(
        Rect::from_center_size(r.center(), egui::vec2(cross_w, r.height())),
        0.0,
        WHITE,
    );
    painter.rect_filled(
        Rect::from_center_size(r.center(), egui::vec2(r.width(), cross_w)),
        0.0,
        WHITE,
    );
    painter.rect_filled(
        Rect::from_center_size(r.center(), egui::vec2(cross_r, r.height())),
        0.0,
        RED,
    );
    painter.rect_filled(
        Rect::from_center_size(r.center(), egui::vec2(r.width(), cross_r)),
        0.0,
        RED,
    );
}

fn paint_blue_ensign(painter: &egui::Painter, r: Rect, star_colors: &[Color32]) {
    painter.rect_filled(r, 0.0, NAVY);
    paint_union_jack(painter, subrect(r, 0.0, 0.0, 0.50, 0.50));
    let positions = [(0.74, 0.28), (0.82, 0.52), (0.74, 0.76)];
    for (idx, &color) in star_colors.iter().enumerate() {
        if let Some(&(fx, fy)) = positions.get(idx) {
            paint_star(painter, pt(r, fx, fy), r.height() * 0.085, color);
        }
    }
    if star_colors.len() > 1 {
        paint_star(
            painter,
            pt(r, 0.25, 0.74),
            r.height() * 0.10,
            star_colors[0],
        );
    }
}

fn paint_crescent(painter: &egui::Painter, center: Pos2, radius: f32, fg: Color32, bg: Color32) {
    painter.circle_filled(center, radius, fg);
    painter.circle_filled(
        Pos2::new(center.x + radius * 0.34, center.y),
        radius * 0.80,
        bg,
    );
}

#[allow(clippy::too_many_arguments)]
fn paint_shield(
    painter: &egui::Painter,
    r: Rect,
    fx: f32,
    fy: f32,
    fw: f32,
    fh: f32,
    fill: Color32,
    accent: Color32,
) {
    let rect = Rect::from_center_size(pt(r, fx, fy), egui::vec2(r.width() * fw, r.height() * fh));
    painter.rect_filled(rect, CornerRadius::same(2), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(2),
        Stroke::new(1.0, accent),
        StrokeKind::Inside,
    );
}

fn paint_star(painter: &egui::Painter, center: Pos2, radius: f32, color: Color32) {
    if radius < 1.2 {
        painter.circle_filled(center, radius.max(0.8), color);
        return;
    }
    let inner = radius * 0.42;
    let mut pts = Vec::with_capacity(10);
    for i in 0..10 {
        let rad = if i % 2 == 0 { radius } else { inner };
        let angle = -FRAC_PI_2 + TAU * (i as f32 / 10.0);
        pts.push(Pos2::new(
            center.x + angle.cos() * rad,
            center.y + angle.sin() * rad,
        ));
    }
    // Paint as 5 triangles from center so concave star always fills cleanly in egui.
    for i in 0..5 {
        let p_prev = pts[(i * 2 + 9) % 10];
        let p_tip = pts[i * 2];
        let p_next = pts[(i * 2 + 1) % 10];
        painter.add(Shape::convex_polygon(
            vec![center, p_prev, p_tip, p_next],
            color,
            Stroke::NONE,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_world_nation_has_an_explicit_flag() {
        let mut count = 0usize;
        for iso in crate::economy::world_isos() {
            assert!(
                has_explicit_flag(iso),
                "ISO {iso} is missing an explicit flag design in flags.rs"
            );
            count += 1;
        }
        assert!(count >= 170, "expected ~173 nations, got {count}");
    }

    #[test]
    fn paint_flag_renders_all_nations_without_panicking() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            for iso in crate::economy::world_isos() {
                let rect = draw_flag(ui, iso, 16.0);
                assert!(rect.width() > rect.height());
            }
        });
        output.textures_delta.clear();
    }
}
