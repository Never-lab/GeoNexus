//! Icon names. The drawings are the cells of `assets/ui/icons.svg`, in this order.

use crate::skin::{self, Skin};
use bevy_egui::egui::{self, Color32, Rect, Ui};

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
    AlertTriangle,
    Close,
    Menu,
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
    FileText,
    Swords,
    Newspaper,
    Map,
}

/// Paints `icon` centered inside `rect` in the given colour.
pub fn paint(painter: &egui::Painter, icon: Icon, rect: Rect, color: Color32) {
    let side = rect.width().min(rect.height());
    let square = Rect::from_center_size(rect.center(), egui::Vec2::splat(side));
    skin::image(
        painter,
        Skin::Icons,
        square,
        skin::icon_uv(icon as usize),
        color,
    );
}

/// Allocates a square and paints `icon` centered inside it.
pub fn icon(ui: &mut Ui, icon: Icon, size: f32, color: Color32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    paint(ui.painter(), icon, rect, color);
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sheet_has_one_drawing_per_icon() {
        let svg = include_str!("../assets/ui/icons.svg");
        let names: Vec<&str> = svg
            .split("<g id=\"")
            .skip(1)
            .filter_map(|cell| cell.split('"').next())
            .collect();
        assert_eq!(names.len(), Icon::Map as usize + 1);
        assert_eq!(names[Icon::Play as usize], "Play");
        assert_eq!(names[Icon::Globe as usize], "Globe");
        assert_eq!(names[Icon::Map as usize], "Map");
    }
}
