//! Where the Shapes window stands: docked at the left of the drawing area with a divider that sizes it, floating over the drawing, or minimised
//! to a strip (and -24 to -27).
//!
//! The docked pane is an egui panel, whose width egui keeps while the strip or the floating window stands in its place, so that the pane comes
//! back as wide as it was. **Floating**: a drag of the heading let go over the drawing, or Float Window, makes the pane a window of its own over
//! the drawing, as large as it was docked; the heading moves it, its edges size it, and a double-click on the heading docks it again. The floating window is the frame
//! every window that floats has (`inner_window.rs`) and is kept whole inside the program's window.

use egui::{Frame, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, pos2, vec2};

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::stencils::metrics::{self, MIN_WIDTH, Metrics};
use crate::window::inner_window::Window;
use crate::window::theme::Tokens;
use crate::window::widgets::{self, paint_button_bg};

/// Space round the strip's tiles, in points.
const STRIP_GAP: f32 = 2.0;

impl DiacraftApp {
    /// The pane docked at the left, `left` points from the window's edge, as wide as the person made it.
    pub(super) fn shapes_docked(&mut self, ui: &mut Ui, t: &Tokens) {
        let m = metrics::at(ui.ctx().pixels_per_point());
        let screen = ui.ctx().content_rect().width();
        let panel = egui::Panel::left("shapes")
            .resizable(true)
            .default_size(m.left + m.starting_width(screen))
            .size_range((m.left + MIN_WIDTH)..=(m.left + Metrics::widest(screen)))
            .show_separator_line(false)
            .frame(Frame::new().fill(t.panel_fill))
            .show(ui, |ui| {
                let area = ui.max_rect();
                // A child lays the pane out beside the gap at the left, and the panel is told it is full, or it would shrink to nothing.
                ui.set_min_size(area.size());
                let pane = area.with_min_x((area.left() + m.left).min(area.right()));
                self.ui.panes.floats.note_docked(Window::Shapes, pane.size());
                let mut child = ui.new_child(UiBuilder::new().max_rect(pane));
                child.set_clip_rect(pane.intersect(ui.clip_rect()));
                self.pane_body(&mut child, t, &m, pane);
            });
        let rect = panel.response.rect;
        ui.painter().vline(rect.right(), rect.y_range(), Stroke::new(1.0, t.separator));
        self.note("shapes.resize", Rect::from_center_size(pos2(rect.right(), rect.center().y), vec2(4.0, rect.height())), true);
    }

    /// The pane floating over the drawing, in the frame every floating window has.
    pub(super) fn shapes_floating(&mut self, ctx: &egui::Context, t: &Tokens) {
        self.float_frame(ctx, t, Window::Shapes, |app, ui, rect| {
            let m = metrics::at(ui.ctx().pixels_per_point());
            app.pane_body(ui, t, &m, rect);
        });
    }

    /// The pane minimised to a strip: the arrow that expands it, the More Shapes icon, and one column of the masters of the
    /// stencil on view, as large as the strip holds.
    pub(super) fn shapes_strip(&mut self, ui: &mut Ui, t: &Tokens) {
        let m = metrics::at(ui.ctx().pixels_per_point());
        let panel =
            egui::Panel::left("shapes_strip").exact_size(m.strip).show_separator_line(false).frame(Frame::new().fill(t.panel_fill)).show(ui, |ui| {
                let area = ui.max_rect();
                ui.set_min_size(area.size());
                self.note("shapes.strip", area, true);
                self.strip_expand(ui, t, area);
                let below = self.strip_more(ui, t, area);
                let tiles = Rect::from_min_max(pos2(area.left(), below), area.max);
                let mut child = ui.new_child(UiBuilder::new().max_rect(tiles));
                child.set_clip_rect(tiles.intersect(ui.clip_rect()));
                let side = (area.width() - 2.0 * (m.left + STRIP_GAP)).max(8.0);
                self.strip_tiles(&mut child, t, side);
            });
        let rect = panel.response.rect;
        ui.painter().vline(rect.right(), rect.y_range(), Stroke::new(1.0, t.separator));
    }

    /// The arrow at the top of the strip.
    fn strip_expand(&mut self, ui: &mut Ui, t: &Tokens, area: Rect) {
        let r = Rect::from_center_size(pos2(area.center().x, area.top() + 15.0), vec2(24.0, 22.0));
        let resp = ui.interact(r, ui.scope_id().with("shapes_expand"), Sense::click());
        widgets::name_button(&resp, true, "Expand the Shapes window");
        paint_button_bg(ui, r, &resp, true, false, t, 4);
        super::paint_chevron(ui, r.center(), false, t.text);
        self.note("shapes.expand", r, true);
        self.pane_focusable(ui, &resp, super::keys::Part::Expand);
        self.shapes_pane_menu(&resp, t);
        if resp.screen_tip("Expand the Shapes window").clicked() {
            self.ui.shapes_collapsed = false;
        }
    }

    /// The More Shapes icon under the arrow; → the bottom of the strip's heading.
    fn strip_more(&mut self, ui: &mut Ui, t: &Tokens, area: Rect) -> f32 {
        let r = Rect::from_center_size(pos2(area.center().x, area.top() + 43.0), vec2(28.0, 26.0));
        let resp = ui.interact(r, ui.scope_id().with("shapes_strip_more"), Sense::click());
        widgets::name_button(&resp, true, "More Shapes");
        paint_button_bg(ui, r, &resp, true, false, t, 4);
        paint_more_icon(ui, r.center(), t);
        self.note("shapes.stripMore", r, true);
        self.pane_focusable(ui, &resp, super::keys::Part::More);
        let stencils = self.stencil_list();
        let available = std::sync::Arc::clone(&self.ui.stencils.available);
        let mut chosen = None;
        let shown = egui::Popup::menu(&resp.screen_tip("More Shapes"))
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| chosen = self.strip_menu(ui, t, &stencils, &available));
        self.after_more_menu(ui.ctx(), shown.is_some(), chosen);
        let bottom = r.bottom() + 6.0;
        ui.painter().hline(area.left() + 6.0..=area.right() - 6.0, bottom, Stroke::new(1.0, t.separator));
        bottom + 4.0
    }
}

/// A stencil drawn as three shapes: the icon of More Shapes.
fn paint_more_icon(ui: &Ui, c: egui::Pos2, t: &Tokens) {
    let ink = Stroke::new(1.3, t.text);
    let painter = ui.painter();
    painter.rect_stroke(Rect::from_center_size(c + vec2(-4.5, -4.0), vec2(8.0, 6.0)), 1.0, ink, StrokeKind::Middle);
    painter.circle_stroke(c + vec2(5.0, -4.0), 3.5, ink);
    painter.add(egui::Shape::closed_line(vec![c + vec2(0.0, 1.0), c + vec2(5.0, 8.0), c + vec2(-5.0, 8.0)], ink));
}
