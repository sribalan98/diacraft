//! The rows of Switch Windows in the View tab: one for each window of the drawing, in the order they were opened, the one in front ticked.
//!
//! A row brings its window to the front (`window.showView`). The rows of the first nine windows take the KeyTips 1 to 9. Close Window, DiaCraft's own row,
//! follows them in the menu's items.

use egui::{Align2, Rect, Sense, Stroke, Ui, pos2, vec2};

use super::controls::{self, Cx};
use crate::app::DiacraftApp;
use crate::window::theme::{self, size};
use crate::window::widgets::{self, label_colour, paint_button_bg};

/// The least width of the menu, in points: room for a drawing's name, a colon and a number.
pub(crate) const WIDTH: f32 = 240.0;

/// The room before a name, for the tick.
const BEFORE: f32 = 30.0;

/// The name of the row's element for the window `id`: the menu's control, and the window.
pub(crate) fn element(id: u32) -> String {
    format!("menu.WindowSwitchWindowsMenuWord.{id}")
}

/// Draws the rows.
pub(crate) fn rows(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx) {
    let font = theme::font(size::LABEL);
    for row in app.view_rows() {
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width().max(WIDTH - 12.0), 24.0), Sense::click());
        widgets::name_check(&resp, true, row.active, &row.title);
        paint_button_bg(ui, rect, &resp, true, false, &cx.t, 3);
        if row.active {
            tick(ui, &cx, rect);
        }
        let shown = controls::elided(ui, &row.title, &font, rect.width() - BEFORE - 12.0);
        ui.painter().text(pos2(rect.left() + BEFORE, rect.center().y), Align2::LEFT_CENTER, shown, font.clone(), label_colour(&cx.t, true));
        let name = element(row.id);
        app.keytips_row(&name, resp.id, true);
        app.note(name, rect, true);
        if resp.clicked() {
            app.show_view_of_row(row.id);
            controls::chosen(app, ui);
        }
    }
}

/// The check mark at the left of a row.
fn tick(ui: &Ui, cx: &Cx, rect: Rect) {
    let b = Rect::from_center_size(pos2(rect.left() + 14.0, rect.center().y), vec2(10.0, 10.0));
    let (a, m, z) = (b.left_top() + vec2(0.5, 5.0), b.left_top() + vec2(3.5, 8.0), b.left_top() + vec2(9.5, 1.5));
    ui.painter().line_segment([a, m], Stroke::new(1.6, cx.t.text));
    ui.painter().line_segment([m, z], Stroke::new(1.6, cx.t.text));
}
