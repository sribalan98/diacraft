//! One row of Drawing Explorer as it is painted: its indent, the arrow that opens it, a small icon and its words.

use egui::{Align2, CornerRadius, Id, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, pos2, vec2};

use super::tree::{Line, Node};
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, paint_button_bg};

/// The height of a row, in points.
pub(super) const ROW_H: f32 = 22.0;
/// The indent of one level, in points, and the levels the rows stop moving right after: a group a hundred deep keeps its name on screen.
const INDENT: f32 = 12.0;
const MOST_INDENTED: usize = 10;
/// The widths of the arrow's place and of the icon's, in points.
const ARROW_W: f32 = 14.0;
const ICON_W: f32 = 18.0;

/// What a row's icon shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Glyph {
    None,
    Folder,
    Page,
    Shape,
    Group,
    Connector,
    Guide,
    Layer,
    Style,
    Master,
}

/// What a row looks like.
pub(super) struct Look<'a> {
    pub words: &'a str,
    pub glyph: Glyph,
    /// Its shape is selected, or its page is on view.
    pub marked: bool,
}

/// The answers of a row: the row's own, and the arrow's where it has one.
pub(super) struct Row {
    pub row: Response,
    pub arrow: Option<Response>,
    /// Where the row's words are, for a box that replaces them.
    pub words: Rect,
}

/// The element's name of a row, as `ui.elements` calls it.
pub(super) fn element_of(node: Node) -> String {
    match node {
        Node::Branch(branch) => format!("explorer.branch.{}", branch.word()),
        Node::Page(page) => format!("explorer.page.{page}"),
        Node::Shapes(page) => format!("explorer.shapes.{page}"),
        Node::Layers(page) => format!("explorer.layers.{page}"),
        Node::Layer { page, ix } => format!("explorer.layer.{page}.{ix}"),
        Node::Shape { page, id } => format!("explorer.shape.{page}.{id}"),
        Node::Members { page, id } => format!("explorer.members.{page}.{id}"),
        Node::Style(id) => format!("explorer.style.{id}"),
        Node::Master(id) => format!("explorer.master.{id}"),
    }
}

/// Lays out and paints one row.
pub(super) fn draw(ui: &mut Ui, t: &Tokens, line: &Line, look: &Look<'_>) -> Row {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, ROW_H), Sense::hover());
    let id = Id::unique(("explorer.row", line.node));
    let row = ui.interact(rect, id, Sense::click());
    let left = rect.left() + 4.0 + INDENT * line.depth.min(MOST_INDENTED) as f32;
    let arrow_rect = Rect::from_min_size(pos2(left, rect.top()), vec2(ARROW_W, ROW_H));
    let arrow = line.folder.then(|| ui.interact(arrow_rect, id.with("arrow"), Sense::click()));
    let words = Rect::from_min_max(pos2(arrow_rect.right() + if look.glyph == Glyph::None { 0.0 } else { ICON_W }, rect.top()), rect.max);
    row.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListItem, true, look.marked, look.words));
    if look.marked {
        ui.painter().rect_filled(rect, CornerRadius::same(3), t.accent_soft);
    } else {
        paint_button_bg(ui, rect, &row, true, false, t, 3);
    }
    if row.has_focus() {
        ui.painter().rect_stroke(rect.shrink(0.5), CornerRadius::same(3), Stroke::new(1.0, t.accent), egui::StrokeKind::Inside);
    }
    if let Some(arrow) = &arrow {
        widgets::name_toggle(arrow, true, line.open, &format!("Open or close {}", look.words));
        paint_arrow(ui, arrow_rect.center(), line.open, t.text);
    }
    paint_glyph(ui, pos2(arrow_rect.right() + ICON_W / 2.0, rect.center().y), look.glyph, t);
    let font = if matches!(line.node, Node::Branch(_)) { theme::font_strong(size::LABEL) } else { theme::font(size::LABEL) };
    ui.painter().with_clip_rect(words).text(pos2(words.left() + 2.0, rect.center().y), Align2::LEFT_CENTER, look.words, font, t.text);
    Row { row, arrow, words }
}

/// A small triangle: pointing right when the folder is closed, down when it is open.
fn paint_arrow(ui: &Ui, c: Pos2, open: bool, colour: egui::Color32) {
    let pts = if open {
        vec![c + vec2(-4.0, -2.5), c + vec2(4.0, -2.5), c + vec2(0.0, 3.0)]
    } else {
        vec![c + vec2(-2.5, -4.0), c + vec2(3.0, 0.0), c + vec2(-2.5, 4.0)]
    };
    ui.painter().add(Shape::convex_polygon(pts, colour, Stroke::NONE));
}

/// The icon of a row, drawn in code in the text's colour.
fn paint_glyph(ui: &Ui, c: Pos2, glyph: Glyph, t: &Tokens) {
    let painter = ui.painter();
    let pen = Stroke::new(1.0, t.text_dim);
    let square = |at: Pos2, side: f32| Rect::from_center_size(at, vec2(side, side));
    let outline = |r: Rect, stroke: Stroke| {
        painter.rect_stroke(r, CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
    };
    match glyph {
        Glyph::None => {}
        Glyph::Folder => {
            let body = Rect::from_min_size(c + vec2(-6.0, -3.0), vec2(12.0, 8.0));
            outline(body, pen);
            painter.line_segment([c + vec2(-6.0, -5.0), c + vec2(-1.0, -5.0)], pen);
        }
        Glyph::Page => outline(Rect::from_center_size(c, vec2(9.0, 12.0)), pen),
        Glyph::Shape => outline(square(c, 10.0), pen),
        Glyph::Group => {
            outline(square(c + vec2(-2.0, -2.0), 8.0), pen);
            outline(square(c + vec2(2.0, 2.0), 8.0), pen);
        }
        Glyph::Connector => {
            painter.line_segment([c + vec2(-5.0, 4.0), c + vec2(5.0, -4.0)], pen);
            painter.circle_filled(c + vec2(-5.0, 4.0), 1.8, t.text_dim);
            painter.circle_filled(c + vec2(5.0, -4.0), 1.8, t.text_dim);
        }
        Glyph::Guide => {
            for x in [-6.0_f32, -1.0, 4.0] {
                painter.line_segment([c + vec2(x, 0.0), c + vec2(x + 3.0, 0.0)], pen);
            }
        }
        Glyph::Layer => {
            for y in [-3.0_f32, 0.0, 3.0] {
                painter.line_segment([c + vec2(-5.0, y), c + vec2(5.0, y)], pen);
            }
        }
        Glyph::Style => {
            painter.circle_stroke(c, 5.0, pen);
        }
        Glyph::Master => {
            painter.add(Shape::closed_line(vec![c + vec2(0.0, -6.0), c + vec2(6.0, 0.0), c + vec2(0.0, 6.0), c + vec2(-6.0, 0.0)], pen));
        }
    }
}
