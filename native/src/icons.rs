//! Vector line icons drawn through the egui `Painter` in a 24-unit lucide-like
//! grid. The default egui font does not cover emoji/unicode symbols reliably,
//! so menus, modals and the HUD use these stroke glyphs instead.

use bevy_egui::egui::{self, Color32, CornerRadius, Pos2, Rect, Shape, Stroke, StrokeKind, Ui};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Play,
    Pause,
    Save,
    Sliders,
    Keyboard,
    Home,
    Power,
    Volume,
    Mute,
    Search,
    FolderOpen,
    Trash,
    Shield,
    Globe,
    Compass,
    Award,
    AlertTriangle,
    Close,
    Menu,
    Monitor,
    ArrowLeft,
    ArrowRight,
    ChevronRight,
    Activity,
    BarChart3,
    Zap,
    Scale,
    Crown,
    Landmark,
    Eye,
    Users,
    FileText,
    Vote,
    Briefcase,
    Swords,
    Newspaper,
    Map,
}

struct Pen<'a> {
    painter: &'a egui::Painter,
    origin: Pos2,
    scale: f32,
    stroke: Stroke,
}

impl Pen<'_> {
    fn p(&self, x: f32, y: f32) -> Pos2 {
        self.origin + egui::vec2(x * self.scale, y * self.scale)
    }

    fn line(&self, x1: f32, y1: f32, x2: f32, y2: f32) {
        self.painter
            .line_segment([self.p(x1, y1), self.p(x2, y2)], self.stroke);
    }

    fn poly(&self, points: &[(f32, f32)], closed: bool) {
        let pts: Vec<Pos2> = points.iter().map(|(x, y)| self.p(*x, *y)).collect();
        if closed {
            self.painter.add(Shape::closed_line(pts, self.stroke));
        } else {
            self.painter.add(Shape::line(pts, self.stroke));
        }
    }

    fn circle(&self, cx: f32, cy: f32, r: f32) {
        self.painter
            .circle_stroke(self.p(cx, cy), r * self.scale, self.stroke);
    }

    fn dot(&self, cx: f32, cy: f32, r: f32, color: Color32) {
        self.painter
            .circle_filled(self.p(cx, cy), r * self.scale, color);
    }

    fn rect(&self, x1: f32, y1: f32, x2: f32, y2: f32, radius: f32) {
        self.painter.rect_stroke(
            Rect::from_min_max(self.p(x1, y1), self.p(x2, y2)),
            CornerRadius::same((radius * self.scale).round().clamp(0.0, 255.0) as u8),
            self.stroke,
            StrokeKind::Middle,
        );
    }

    fn arc(&self, cx: f32, cy: f32, r: f32, start_deg: f32, end_deg: f32, steps: usize) {
        let mut pts = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let angle = (start_deg + (end_deg - start_deg) * t).to_radians();
            pts.push(self.p(cx + r * angle.cos(), cy + r * angle.sin()));
        }
        self.painter.add(Shape::line(pts, self.stroke));
    }
}

/// Paints `icon` centered inside `rect` with the given stroke colour.
pub fn paint(painter: &egui::Painter, icon: Icon, rect: Rect, color: Color32) {
    let side = rect.width().min(rect.height());
    if side <= 0.0 {
        return;
    }
    let scale = side / 24.0;
    let origin = rect.center() - egui::vec2(12.0 * scale, 12.0 * scale);
    let stroke_width = (2.0 * scale).clamp(1.15, 2.6);
    let pen = Pen {
        painter,
        origin,
        scale,
        stroke: Stroke::new(stroke_width, color),
    };
    match icon {
        Icon::Play => pen.poly(&[(8.0, 5.0), (19.0, 12.0), (8.0, 19.0)], true),
        Icon::Pause => {
            pen.line(9.0, 5.0, 9.0, 19.0);
            pen.line(15.0, 5.0, 15.0, 19.0);
        }
        Icon::Save => {
            pen.poly(
                &[
                    (5.0, 3.5),
                    (16.0, 3.5),
                    (20.5, 8.0),
                    (20.5, 20.5),
                    (3.5, 20.5),
                    (3.5, 3.5),
                ],
                true,
            );
            pen.rect(7.5, 14.0, 16.5, 20.5, 0.8);
            pen.rect(7.0, 3.5, 14.5, 8.5, 0.8);
        }
        Icon::Sliders => {
            for (y, knob) in [(6.0, 15.0), (12.0, 8.0), (18.0, 13.0)] {
                pen.line(3.0, y, knob - 3.0, y);
                pen.line(knob + 3.0, y, 21.0, y);
                pen.circle(knob, y, 2.5);
            }
        }
        Icon::Keyboard => {
            pen.rect(2.5, 6.0, 21.5, 18.0, 2.0);
            for x in [6.0, 9.5, 13.0, 16.5] {
                pen.line(x, 9.5, x + 0.4, 9.5);
            }
            for x in [6.5, 10.0, 13.5, 17.0] {
                pen.line(x, 13.0, x + 0.4, 13.0);
            }
            pen.line(8.0, 15.8, 16.0, 15.8);
        }
        Icon::Home => {
            pen.poly(&[(3.0, 11.0), (12.0, 3.0), (21.0, 11.0)], false);
            pen.poly(&[(5.5, 9.5), (5.5, 20.5), (18.5, 20.5), (18.5, 9.5)], false);
            pen.poly(
                &[(10.0, 20.5), (10.0, 14.0), (14.0, 14.0), (14.0, 20.5)],
                false,
            );
        }
        Icon::Power => {
            pen.line(12.0, 3.0, 12.0, 11.5);
            pen.arc(12.0, 13.0, 8.0, -55.0, 235.0, 24);
        }
        Icon::Volume => {
            pen.poly(
                &[
                    (3.5, 9.0),
                    (7.5, 9.0),
                    (12.5, 5.0),
                    (12.5, 19.0),
                    (7.5, 15.0),
                    (3.5, 15.0),
                ],
                true,
            );
            pen.arc(13.0, 12.0, 4.5, -55.0, 55.0, 8);
            pen.arc(13.0, 12.0, 8.0, -52.0, 52.0, 10);
        }
        Icon::Mute => {
            pen.poly(
                &[
                    (3.0, 9.0),
                    (7.0, 9.0),
                    (11.5, 5.0),
                    (11.5, 19.0),
                    (7.0, 15.0),
                    (3.0, 15.0),
                ],
                true,
            );
            pen.line(15.5, 9.0, 21.0, 15.0);
            pen.line(21.0, 9.0, 15.5, 15.0);
        }
        Icon::Search => {
            pen.circle(10.5, 10.5, 6.5);
            pen.line(15.5, 15.5, 21.0, 21.0);
        }
        Icon::FolderOpen => {
            pen.poly(
                &[
                    (3.0, 19.0),
                    (3.0, 6.5),
                    (9.5, 6.5),
                    (11.5, 9.0),
                    (20.0, 9.0),
                    (20.0, 11.5),
                ],
                false,
            );
            pen.poly(
                &[(3.0, 19.0), (6.5, 11.5), (22.5, 11.5), (19.0, 19.0)],
                true,
            );
        }
        Icon::Trash => {
            pen.line(4.0, 7.0, 20.0, 7.0);
            pen.poly(&[(9.0, 7.0), (9.0, 4.0), (15.0, 4.0), (15.0, 7.0)], false);
            pen.poly(&[(6.0, 7.0), (7.0, 20.5), (17.0, 20.5), (18.0, 7.0)], false);
            pen.line(10.0, 11.0, 10.0, 17.0);
            pen.line(14.0, 11.0, 14.0, 17.0);
        }
        Icon::Shield => {
            pen.poly(
                &[
                    (12.0, 3.0),
                    (19.5, 5.6),
                    (19.5, 12.0),
                    (12.0, 21.0),
                    (4.5, 12.0),
                    (4.5, 5.6),
                ],
                true,
            );
        }
        Icon::Globe => {
            pen.circle(12.0, 12.0, 9.0);
            let mut ellipse = Vec::new();
            for i in 0..=32 {
                let t = i as f32 / 32.0 * std::f32::consts::TAU;
                ellipse.push(pen.p(12.0 + 4.2 * t.sin(), 12.0 - 9.0 * t.cos()));
            }
            pen.painter.add(Shape::closed_line(ellipse, pen.stroke));
            pen.line(3.0, 12.0, 21.0, 12.0);
            pen.arc(12.0, 5.2, 8.0, 160.0, 20.0, 10);
            pen.arc(12.0, 18.8, 8.0, -20.0, 200.0, 10);
        }
        Icon::Compass => {
            pen.circle(12.0, 12.0, 9.0);
            pen.poly(
                &[(16.2, 7.8), (14.0, 14.0), (7.8, 16.2), (10.0, 10.0)],
                true,
            );
        }
        Icon::Award => {
            pen.circle(12.0, 9.0, 5.5);
            pen.poly(
                &[
                    (8.5, 13.5),
                    (7.5, 21.0),
                    (12.0, 18.5),
                    (16.5, 21.0),
                    (15.5, 13.5),
                ],
                false,
            );
        }
        Icon::AlertTriangle => {
            pen.poly(&[(12.0, 3.5), (21.5, 20.0), (2.5, 20.0)], true);
            pen.line(12.0, 9.0, 12.0, 14.0);
            pen.dot(12.0, 17.0, 1.15, pen.stroke.color);
        }
        Icon::Close => {
            pen.line(6.0, 6.0, 18.0, 18.0);
            pen.line(18.0, 6.0, 6.0, 18.0);
        }
        Icon::Menu => {
            pen.line(4.0, 6.0, 20.0, 6.0);
            pen.line(4.0, 12.0, 20.0, 12.0);
            pen.line(4.0, 18.0, 20.0, 18.0);
        }
        Icon::Monitor => {
            pen.rect(2.5, 4.0, 21.5, 16.0, 2.0);
            pen.line(12.0, 16.0, 12.0, 20.5);
            pen.line(8.0, 20.5, 16.0, 20.5);
        }
        Icon::ArrowLeft => {
            pen.line(19.0, 12.0, 5.0, 12.0);
            pen.poly(&[(11.0, 6.0), (5.0, 12.0), (11.0, 18.0)], false);
        }
        Icon::ArrowRight => {
            pen.line(5.0, 12.0, 19.0, 12.0);
            pen.poly(&[(13.0, 6.0), (19.0, 12.0), (13.0, 18.0)], false);
        }
        Icon::ChevronRight => {
            pen.poly(&[(9.0, 5.0), (16.0, 12.0), (9.0, 19.0)], false);
        }
        Icon::Activity => {
            pen.poly(
                &[
                    (2.5, 12.0),
                    (7.5, 12.0),
                    (10.0, 5.0),
                    (14.0, 19.0),
                    (16.5, 12.0),
                    (21.5, 12.0),
                ],
                false,
            );
        }
        Icon::BarChart3 => {
            pen.line(6.0, 20.0, 6.0, 13.0);
            pen.line(12.0, 20.0, 12.0, 6.0);
            pen.line(18.0, 20.0, 18.0, 15.0);
        }
        Icon::Zap => {
            pen.poly(
                &[
                    (13.0, 2.5),
                    (4.5, 13.5),
                    (11.5, 13.5),
                    (10.5, 21.5),
                    (19.5, 10.5),
                    (12.5, 10.5),
                ],
                true,
            );
        }
        Icon::Scale => {
            pen.line(12.0, 4.0, 12.0, 20.0);
            pen.line(4.0, 7.0, 20.0, 7.0);
            pen.line(8.0, 20.0, 16.0, 20.0);
            pen.arc(7.0, 10.0, 4.0, 0.0, 180.0, 8);
            pen.arc(17.0, 10.0, 4.0, 0.0, 180.0, 8);
        }
        Icon::Crown => {
            pen.poly(
                &[
                    (3.5, 18.5),
                    (5.0, 7.5),
                    (9.5, 12.0),
                    (12.0, 4.5),
                    (14.5, 12.0),
                    (19.0, 7.5),
                    (20.5, 18.5),
                ],
                true,
            );
            pen.line(5.0, 21.0, 19.0, 21.0);
        }
        Icon::Landmark => {
            pen.poly(&[(3.0, 10.0), (12.0, 4.0), (21.0, 10.0)], true);
            pen.line(4.0, 10.0, 20.0, 10.0);
            for x in [6.5, 10.5, 13.5, 17.5] {
                pen.line(x, 11.5, x, 18.0);
            }
            pen.line(3.0, 20.5, 21.0, 20.5);
        }
        Icon::Eye => {
            let mut upper = Vec::new();
            let mut lower = Vec::new();
            for i in 0..=12 {
                let t = i as f32 / 12.0;
                let x = 2.5 + 19.0 * t;
                let lift = 6.0 * (std::f32::consts::PI * t).sin();
                upper.push(pen.p(x, 12.0 - lift));
                lower.push(pen.p(x, 12.0 + lift));
            }
            pen.painter.add(Shape::line(upper, pen.stroke));
            pen.painter.add(Shape::line(lower, pen.stroke));
            pen.circle(12.0, 12.0, 2.6);
        }
        Icon::Users => {
            pen.circle(9.0, 8.0, 3.0);
            pen.poly(
                &[
                    (3.0, 20.0),
                    (4.5, 15.5),
                    (9.0, 14.2),
                    (13.5, 15.5),
                    (15.0, 20.0),
                ],
                false,
            );
            pen.circle(17.5, 9.0, 2.3);
            pen.poly(
                &[(16.0, 14.8), (19.0, 14.2), (21.0, 16.0), (21.5, 20.0)],
                false,
            );
        }
        Icon::FileText => {
            pen.poly(
                &[
                    (5.0, 3.5),
                    (14.5, 3.5),
                    (19.0, 8.0),
                    (19.0, 20.5),
                    (5.0, 20.5),
                ],
                true,
            );
            pen.poly(&[(14.5, 3.5), (14.5, 8.0), (19.0, 8.0)], false);
            pen.line(8.5, 12.0, 15.5, 12.0);
            pen.line(8.5, 15.5, 15.5, 15.5);
            pen.line(8.5, 18.5, 12.5, 18.5);
        }
        Icon::Vote => {
            pen.rect(3.5, 13.5, 20.5, 21.0, 1.5);
            pen.line(8.0, 13.5, 16.0, 13.5);
            pen.poly(&[(8.0, 10.5), (10.8, 13.0), (16.0, 6.5)], false);
        }
        Icon::Briefcase => {
            pen.rect(3.0, 7.0, 21.0, 20.0, 2.0);
            pen.poly(&[(8.0, 7.0), (8.0, 4.5), (16.0, 4.5), (16.0, 7.0)], false);
            pen.line(3.0, 12.5, 21.0, 12.5);
            pen.line(10.5, 12.5, 13.5, 12.5);
        }
        Icon::Swords => {
            // Blade A: bottom-left grip to top-right tip.
            pen.line(19.5, 4.5, 9.0, 15.0);
            pen.line(7.5, 12.5, 11.5, 16.5);
            pen.line(9.0, 15.0, 4.5, 19.5);
            // Blade B: bottom-right grip to top-left tip.
            pen.line(4.5, 4.5, 15.0, 15.0);
            pen.line(16.5, 12.5, 12.5, 16.5);
            pen.line(15.0, 15.0, 19.5, 19.5);
        }
        Icon::Newspaper => {
            pen.rect(3.5, 5.0, 20.5, 19.0, 2.0);
            pen.line(7.5, 9.0, 7.5, 15.0);
            pen.line(11.0, 9.0, 17.0, 9.0);
            pen.line(11.0, 12.5, 17.0, 12.5);
            pen.line(11.0, 16.0, 15.0, 16.0);
        }
        Icon::Map => {
            pen.poly(
                &[
                    (3.0, 6.0),
                    (8.5, 4.0),
                    (15.5, 6.0),
                    (21.0, 4.0),
                    (21.0, 18.0),
                    (15.5, 20.0),
                    (8.5, 18.0),
                    (3.0, 20.0),
                ],
                true,
            );
            pen.line(8.5, 4.0, 8.5, 18.0);
            pen.line(15.5, 6.0, 15.5, 20.0);
        }
    }
}

/// Allocates a square and paints `icon` centered inside it.
pub fn icon(ui: &mut Ui, icon: Icon, size: f32, color: Color32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    paint(ui.painter(), icon, rect, color);
    response
}

/// War-room crest used by the main menu (shield + globe meridians + star).
pub fn paint_war_room_crest(painter: &egui::Painter, rect: Rect, brass: Color32) {
    let side = rect.width().min(rect.height());
    if side <= 0.0 {
        return;
    }
    let s = side / 64.0;
    let o = rect.center() - egui::vec2(32.0 * s, 32.0 * s);
    let p = |x: f32, y: f32| o + egui::vec2(x * s, y * s);
    let brass_soft = Color32::from_rgba_unmultiplied(brass.r(), brass.g(), brass.b(), 107);
    let rim_fill = Color32::from_rgba_unmultiplied(brass.r(), brass.g(), brass.b(), 20);
    let shield_outer = vec![
        p(32.0, 4.0),
        p(54.0, 12.0),
        p(54.0, 30.0),
        p(44.6, 47.0),
        p(32.0, 60.0),
        p(19.4, 47.0),
        p(10.0, 30.0),
        p(10.0, 12.0),
    ];
    painter.add(Shape::convex_polygon(
        shield_outer,
        Color32::from_rgba_unmultiplied(22, 28, 35, 245),
        Stroke::new(2.0 * s, brass),
    ));
    let shield_inner = vec![
        p(32.0, 8.5),
        p(49.5, 15.0),
        p(49.5, 29.8),
        p(41.8, 44.0),
        p(32.0, 55.0),
        p(22.2, 44.0),
        p(14.5, 29.8),
        p(14.5, 15.0),
    ];
    painter.add(Shape::convex_polygon(
        shield_inner,
        rim_fill,
        Stroke::new(1.1 * s, brass_soft),
    ));
    painter.circle_stroke(p(32.0, 31.0), 12.5 * s, Stroke::new(1.4 * s, brass));
    let mut meridian = Vec::new();
    for i in 0..=24 {
        let t = i as f32 / 24.0 * std::f32::consts::TAU;
        meridian.push(p(32.0 + 6.2 * t.sin(), 31.0 - 12.5 * t.cos()));
    }
    painter.add(Shape::closed_line(
        meridian,
        Stroke::new(1.1 * s, brass_soft),
    ));
    painter.line_segment(
        [p(19.5, 31.0), p(44.5, 31.0)],
        Stroke::new(1.1 * s, brass_soft),
    );
    painter.line_segment(
        [p(21.5, 24.5), p(42.5, 24.5)],
        Stroke::new(0.9 * s, brass_soft),
    );
    painter.line_segment(
        [p(21.5, 37.5), p(42.5, 37.5)],
        Stroke::new(0.9 * s, brass_soft),
    );
    let star = vec![
        p(32.0, 13.0),
        p(33.4, 16.2),
        p(36.8, 16.5),
        p(34.2, 18.7),
        p(35.0, 22.0),
        p(32.0, 20.2),
        p(29.0, 22.0),
        p(29.8, 18.7),
        p(27.2, 16.5),
        p(30.6, 16.2),
    ];
    painter.add(Shape::convex_polygon(
        star,
        Color32::from_rgb(223, 208, 166),
        Stroke::NONE,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_allocates_a_stable_square_in_headless_context() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            for glyph in [
                Icon::Play,
                Icon::Pause,
                Icon::Save,
                Icon::Sliders,
                Icon::Keyboard,
                Icon::Home,
                Icon::Power,
                Icon::Volume,
                Icon::Mute,
                Icon::Search,
                Icon::FolderOpen,
                Icon::Trash,
                Icon::Shield,
                Icon::Globe,
                Icon::Compass,
                Icon::Award,
                Icon::AlertTriangle,
                Icon::Close,
                Icon::Menu,
                Icon::Monitor,
                Icon::ArrowLeft,
                Icon::ArrowRight,
                Icon::ChevronRight,
                Icon::Activity,
                Icon::BarChart3,
                Icon::Zap,
                Icon::Scale,
                Icon::Crown,
                Icon::Landmark,
                Icon::Eye,
                Icon::Users,
                Icon::FileText,
                Icon::Vote,
                Icon::Briefcase,
                Icon::Swords,
                Icon::Newspaper,
                Icon::Map,
            ] {
                let response = icon(ui, glyph, 16.0, Color32::WHITE);
                assert_eq!(response.rect.width(), 16.0);
            }
            let (rect, _) = ui.allocate_exact_size(egui::vec2(52.0, 52.0), egui::Sense::hover());
            paint_war_room_crest(ui.painter(), rect, Color32::from_rgb(200, 174, 116));
        });
        output.textures_delta.clear();
    }
}
