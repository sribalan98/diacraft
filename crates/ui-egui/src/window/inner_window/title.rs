//! What a drag of a window's title does: floats a docked window dragged out over the drawing, moves a floating one, and docks it again on a double-click.

use egui::{Id, LayerId, Order, Pos2, Rect, Response, Stroke, StrokeKind, Ui, Vec2};

use super::Window;
use crate::window::theme::Tokens;

/// What the title asked for in this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gesture {
    None,
    /// A docked window was let go over the drawing: float it with its corner here.
    Float(Pos2),
    /// A floating window is dragged: its corner is here.
    Move(Pos2),
    /// A double-click on the title of a floating window: dock it.
    Dock,
}

/// Reads the pointer on the title `response` of `window`, which stands in `pane` (its whole rectangle, the dock's or the floating one's). `grab` is where a drag took hold of the
/// window, from its corner; `canvas` is the drawing area, the only place a docked window is let go to float.
///
/// While a docked window is dragged out of its dock, its outline follows the pointer.
pub(crate) fn title_input(
    ui: &Ui,
    response: &Response,
    window: Window,
    grab: &mut Option<(Window, Vec2)>,
    floating: bool,
    pane: Rect,
    canvas: Option<Rect>,
) -> Gesture {
    let pointer = response.interact_pointer_pos();
    if response.drag_started() {
        let press = ui.input(|i| i.pointer.press_origin()).or(pointer);
        *grab = press.map(|p| (window, p - pane.min));
    }
    let Some((owner, offset)) = *grab else {
        return if response.double_clicked() && floating { Gesture::Dock } else { Gesture::None };
    };
    if owner != window {
        return Gesture::None;
    }
    if response.dragged()
        && let Some(at) = pointer
    {
        if floating {
            return Gesture::Move(at - offset);
        }
        // Not floating yet: the outline of the window follows the pointer once it is out of the dock.
        if !pane.contains(at) {
            outline(ui, Rect::from_min_size(at - offset, pane.size()));
        }
    }
    if response.drag_stopped() {
        *grab = None;
        let released = ui.input(|i| i.pointer.latest_pos()).or(pointer);
        if !floating
            && let Some(at) = released
            && canvas.is_some_and(|c| c.contains(at))
            && !pane.contains(at)
        {
            return Gesture::Float(at - offset);
        }
    }
    Gesture::None
}

/// The outline a window being dragged out of its dock leaves under the pointer.
fn outline(ui: &Ui, rect: Rect) {
    let painter = ui.ctx().layer_painter(LayerId::new(Order::Tooltip, Id::unique("inner_window.drag")));
    painter.rect_stroke(rect, 4.0, Stroke::new(1.0, Tokens::get(ui.ctx()).accent), StrokeKind::Inside);
}
