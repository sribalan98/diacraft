//! The frame of a floating window: its shadow, outline and edges, drawn over the drawing, in a place held whole inside the program's window.

use egui::{Area, Context, Id, Order, Rect, Sense, Shadow, Stroke, StrokeKind, Ui, UiBuilder, Vec2};

use super::{Edges, Place, Window};
use crate::window::theme::Tokens;
use crate::window::widgets;

/// How thick the strip along each side that sizes the window is, and how large the square at each corner is, in points.
const EDGE: f32 = 4.0;
const CORNER: f32 = 10.0;

/// Draws `window` at `place` over the drawing and calls `content` with the window's rectangle to draw what is in it. → the place after the person sized it by an edge, held whole
/// inside the program's window.
///
/// The frame takes the pointer where the content does not, so that nothing under the window is clicked or dragged, and it stays under menus and dialogs.
pub fn show(ctx: &Context, t: &Tokens, window: Window, place: Place, content: impl FnOnce(&mut Ui, Rect)) -> Place {
    let least = window.least();
    let screen = ctx.content_rect();
    let place = place.fitted(least, screen);
    let rect = place.rect();
    let id = Id::unique(("inner_window", window.word()));
    let mut now = place;
    Area::new(id).order(Order::Middle).fixed_pos(place.pos).constrain(false).show(ctx, |ui| {
        let (_, back) = ui.allocate_exact_size(place.size, Sense::click_and_drag());
        widgets::name_button(&back, true, &format!("{} window", window.title()));
        let shadow = Shadow { offset: [0, 2], blur: 10, spread: 0, color: t.page_shadow };
        ui.painter().add(shadow.as_shape(rect, 4.0));
        ui.painter().rect(rect, 4.0, t.panel_fill, Stroke::new(1.0, t.separator), StrokeKind::Outside);
        let mut child = ui.new_child(UiBuilder::new().max_rect(rect));
        child.set_clip_rect(rect);
        content(&mut child, rect);
        now = sized_by_edges(ui, id, place, least);
    });
    now.fitted(least, screen)
}

/// The strip or corner of `rect`, inside it, that sizes the window by `edges`.
fn handle(rect: Rect, edges: Edges) -> Rect {
    let corner = (edges.left || edges.right) && (edges.top || edges.bottom);
    let thick = if corner { CORNER } else { EDGE };
    let (x0, x1) = match (edges.left, edges.right) {
        (true, _) => (rect.left(), rect.left() + thick),
        (_, true) => (rect.right() - thick, rect.right()),
        _ => (rect.left() + CORNER, rect.right() - CORNER),
    };
    let (y0, y1) = match (edges.top, edges.bottom) {
        (true, _) => (rect.top(), rect.top() + thick),
        (_, true) => (rect.bottom() - thick, rect.bottom()),
        _ => (rect.top() + CORNER, rect.bottom() - CORNER),
    };
    Rect::from_x_y_ranges(x0..=x1.max(x0), y0..=y1.max(y0))
}

/// `place` after the drag of an edge in this frame, if there is one.
fn sized_by_edges(ui: &Ui, id: Id, place: Place, least: Vec2) -> Place {
    let mut now = place;
    for (n, edges) in Edges::ALL.into_iter().enumerate() {
        let response = ui.interact(handle(place.rect(), edges), id.with(("edge", n)), Sense::drag());
        if response.hovered() || response.dragged() {
            ui.ctx().set_cursor_icon(edges.cursor());
        }
        if response.dragged() {
            now = now.resized(edges, response.drag_delta(), least);
        }
    }
    now
}
