//! The mini toolbar a finger's tap opens: the strip over the selected shapes with no menu, and the down arrow at its end that opens the menu.

use diacraft_i18n::tl;
use egui::{Context, Painter, Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2, pos2, vec2};

use super::{Open, place, strip_size};
use crate::app::DiacraftApp;
use crate::canvas::touch;
use crate::edit::Cx;
use crate::window::theme::Tokens;

/// The width of the down arrow at the end of the strip, in points.
const MORE_WIDTH: f32 = 24.0;

impl DiacraftApp {
    /// Whether the strip is open over the shapes that are selected.
    pub(crate) fn mini_over_selection(&self) -> bool {
        self.ui.mini.open.as_ref().is_some_and(|open| open.seen.text.is_none() && open.seen.selection == self.ui.edit.selection())
    }

    /// Closes the strip, if it is open.
    pub(crate) fn mini_close(&mut self) {
        self.ui.mini.open = None;
    }

    /// Opens the strip over the shapes selected, with no menu under it, above the box round them (below it where there is no room above).
    pub(crate) fn mini_open_for_finger(&mut self, ctx: &Context, cx: &Cx) {
        self.mini_close();
        let Some(shapes) = self.selection_box(cx) else { return };
        let seen = self.mini_sees(cx);
        let size = strip_size(ctx, seen.table()) + vec2(MORE_WIDTH, 0.0);
        // The handles and the rotation handle are a finger's to reach: the strip stands clear of them.
        let placed = place::place(ctx.content_rect(), shapes.expand(touch::REACH + crate::window::theme::select::ROTATE_CENTRE), size);
        let open = Open {
            age: 1,
            last_pass: ctx.cumulative_pass_nr(),
            menu_up: false,
            seen,
            at: Some(placed.strip),
            moved: None,
            drawn: None,
            finger: true,
        };
        self.ui.mini.shut = false;
        self.ui.mini.keys.clear();
        self.ui.mini.open = Some(open);
        ctx.request_repaint();
    }

    /// The box round the shapes selected, on the screen.
    fn selection_box(&self, cx: &Cx) -> Option<Rect> {
        let mut round = Rect::NOTHING;
        for id in self.ui.edit.selection() {
            for corner in self.scene_corners(*id).into_iter().flatten() {
                round.extend_with(cx.screen_at(corner));
            }
        }
        round.is_finite().then_some(round)
    }

    /// The down arrow at the end of the strip (`at` is its rectangle): the right-click menu of the same shapes.
    pub(super) fn mini_more(&mut self, ui: &mut Ui, at: Rect) {
        let response = ui.interact(at, ui.scope_id().with("more"), Sense::click());
        // i18n: The name of the button of the mini toolbar that opens the right-click menu under a finger.
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tl!("Open menu")));
        let t = Tokens::get(ui.ctx());
        if response.is_pointer_button_down_on() {
            ui.painter().rect_filled(at, 4.0, t.pressed);
        } else if response.hovered() {
            ui.painter().rect_filled(at, 4.0, t.hover);
        }
        chevron(ui.painter(), at.center(), t.text);
        self.note("mini_toolbar.more", at, true);
        if response.clicked() {
            self.ui.touch.ask_strip_menu();
        }
    }
}

/// The room the down arrow takes beside the strip of `lay` points, in the area's own frame.
pub(super) fn more_room(finger: bool) -> Vec2 {
    vec2(if finger { MORE_WIDTH } else { 0.0 }, 0.0)
}

/// The rectangle of the down arrow at the end of a strip whose controls take `controls` of the area `inner`.
pub(super) fn more_rect(inner: Rect, controls: Vec2) -> Rect {
    Rect::from_min_max(pos2(inner.left() + controls.x, inner.top()), inner.max)
}

/// A small triangle that points down, in the middle of `at`.
fn chevron(painter: &Painter, at: Pos2, colour: egui::Color32) {
    let points = vec![at + vec2(-4.0, -2.0), at + vec2(4.0, -2.0), at + vec2(0.0, 3.0)];
    painter.add(Shape::convex_polygon(points, colour, Stroke::NONE));
}
