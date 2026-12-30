//! The one UI skin. Every surface, button, switch and icon is a file in
//! `assets/ui`: SVG sources cooked to PNG by `tools/build_ui_kit.ps1`. To change
//! the look edit the files; this module only puts them on screen.

use bevy_egui::egui::{self, pos2, vec2, Color32, Mesh, Painter, Pos2, Rect, Shape};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Skin {
    Panel,
    Frame,
    Button,
    Primary,
    Field,
    SwitchOn,
    SwitchOff,
    Icons,
    Crest,
}

/// Plates are drawn at 2x with 16 px corners.
const CORNER: f32 = 8.0;
/// Side of one repeat of the panel material, in points.
const PANEL_TILE: f32 = 128.0;
/// Tints of a plate. The files hold the brightest state.
pub const REST: Color32 = Color32::from_gray(214);
pub const HOVER: Color32 = Color32::WHITE;
pub const PRESSED: Color32 = Color32::from_gray(170);

impl Skin {
    fn png(self) -> &'static [u8] {
        match self {
            Self::Panel => include_bytes!("../assets/ui/panel.png"),
            Self::Frame => include_bytes!("../assets/ui/frame.png"),
            Self::Button => include_bytes!("../assets/ui/button.png"),
            Self::Primary => include_bytes!("../assets/ui/primary.png"),
            Self::Field => include_bytes!("../assets/ui/field.png"),
            Self::SwitchOn => include_bytes!("../assets/ui/switch_on.png"),
            Self::SwitchOff => include_bytes!("../assets/ui/switch_off.png"),
            Self::Icons => include_bytes!("../assets/ui/icons.png"),
            Self::Crest => include_bytes!("../assets/ui/crest.png"),
        }
    }

    pub fn texture(self, ctx: &egui::Context) -> egui::TextureId {
        let id = egui::Id::new(("ui_skin", self));
        if let Some(handle) = ctx.data(|data| data.get_temp::<egui::TextureHandle>(id)) {
            return handle.id();
        }
        let (size, bytes) = crate::artwork::decode_hd_png(self.png()).expect("embedded UI skin");
        let handle = ctx.load_texture(
            format!("ui_{self:?}"),
            egui::ColorImage::from_rgba_unmultiplied(size, &bytes),
            egui::TextureOptions::LINEAR_REPEAT,
        );
        ctx.data_mut(|data| data.insert_temp(id, handle.clone()));
        handle.id()
    }
}

/// Whole texture, or the `uv` part of it, over `rect`.
pub fn image(painter: &Painter, skin: Skin, rect: Rect, uv: Rect, tint: Color32) {
    painter.image(skin.texture(painter.ctx()), rect, uv, tint);
}

/// Nine-slice: corners keep their size, edges and centre stretch.
pub fn plate_shape(ctx: &egui::Context, skin: Skin, rect: Rect, tint: Color32) -> Shape {
    let corner = CORNER.min(rect.width() / 2.0).min(rect.height() / 2.0);
    let uv = corner / 32.0;
    let (xs, ys) = (
        [
            rect.left(),
            rect.left() + corner,
            rect.right() - corner,
            rect.right(),
        ],
        [
            rect.top(),
            rect.top() + corner,
            rect.bottom() - corner,
            rect.bottom(),
        ],
    );
    let us = [0.0, uv, 1.0 - uv, 1.0];
    let mut mesh = Mesh::with_texture(skin.texture(ctx));
    for (row, column) in (0..9).map(|cell| (cell / 3, cell % 3)) {
        mesh.add_rect_with_uv(
            Rect::from_min_max(pos2(xs[column], ys[row]), pos2(xs[column + 1], ys[row + 1])),
            Rect::from_min_max(pos2(us[column], us[row]), pos2(us[column + 1], us[row + 1])),
            tint,
        );
    }
    Shape::mesh(mesh)
}

pub fn plate(painter: &Painter, skin: Skin, rect: Rect, tint: Color32) {
    painter.add(plate_shape(painter.ctx(), skin, rect, tint));
}

/// Texture coordinates that tile the panel material across the screen.
fn tile_uv(rect: Rect) -> Rect {
    let at = |p: Pos2| (p.to_vec2() / PANEL_TILE).to_pos2();
    Rect::from_min_max(at(rect.min), at(rect.max))
}

pub fn panel_shape(ctx: &egui::Context, rect: Rect, radius: u8, tint: Color32) -> Shape {
    egui::epaint::RectShape::filled(rect, radius, tint)
        .with_texture(Skin::Panel.texture(ctx), tile_uv(rect))
        .into()
}

/// Panel material that fades in from top to bottom, over header artwork.
pub fn panel_fade(painter: &Painter, rect: Rect) {
    let mut mesh = Mesh::with_texture(Skin::Panel.texture(painter.ctx()));
    mesh.add_rect_with_uv(rect, tile_uv(rect), Color32::WHITE);
    for vertex in &mut mesh.vertices {
        if vertex.pos.y < rect.center().y {
            vertex.color = Color32::TRANSPARENT;
        }
    }
    painter.add(Shape::mesh(mesh));
}

/// Runs `content` and lays the panel material and its rim behind it. `margin`
/// is the inner margin of the frame that surrounds the content.
pub fn surface<R>(
    margin: egui::Margin,
    content: impl FnOnce(&mut egui::Ui) -> R,
) -> impl FnOnce(&mut egui::Ui) -> R {
    move |ui| {
        let slot = ui.painter().add(Shape::Noop);
        let result = content(ui);
        let rect = ui.min_rect() + margin;
        let ctx = ui.ctx().clone();
        ui.painter().set(
            slot,
            Shape::Vec(vec![
                panel_shape(&ctx, rect, crate::theme::RADIUS_LG, Color32::WHITE),
                plate_shape(&ctx, Skin::Frame, rect, Color32::WHITE),
            ]),
        );
        result
    }
}

/// Cell of the icon sheet, 8 per row.
pub fn icon_uv(index: usize) -> Rect {
    let cell = vec2(1.0 / 8.0, 1.0 / 4.0);
    Rect::from_min_size(
        pos2((index % 8) as f32 * cell.x, (index / 8) as f32 * cell.y),
        cell,
    )
}
