//! The row of tabs along the top of the drawing area, one for each view of a drawing that has several.
//!
//! It stands in the look of the page tabs at the bottom, 28 points high. A tab shows the view's name, cut before its number when the name is too long for it, and a cross that
//! closes the view. The row scrolls when the tabs are more than it holds, and brings the tab of the view in front into view when that changes. A press on a tab brings its view
//! to the front (`window.showView`) and a press on its cross closes it (`window.closeView`).

use egui::{Align2, CornerRadius, FontId, Frame, Rect, Role, Sense, Stroke, Ui, UiBuilder, WidgetInfo, pos2, vec2};

use super::{ViewId, names};
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::window::page_tabs::ROW_H;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, text_width};

/// The widest a tab is, in points.
const TAB_MAX_W: f32 = 180.0;

/// The room between two tabs, and before the first.
const GAP: f32 = 2.0;
const MARGIN: f32 = 8.0;

/// The room before a tab's name, and the width of the square the cross is pressed in.
const NAME_PAD: f32 = 13.0;
const CROSS_W: f32 = 28.0;

/// A tab, with the name it shows.
struct Tab {
    id: ViewId,
    /// The whole name, for the tip and for the names of the controls.
    title: String,
    /// The name as the tab shows it, cut to the room.
    shown: String,
    width: f32,
}

impl DiacraftApp {
    /// Draws the row of tabs above the drawing area, when the drawing has several views. The panel takes its room from what is left for the drawing area, which is drawn after it.
    pub(crate) fn view_tabs(&mut self, ui: &mut Ui, t: Tokens) {
        if !self.ui.drawing_views.several() || self.session().document().is_none() {
            return;
        }
        let frame = Frame::new().fill(t.top_bar_fill);
        let panel = egui::Panel::top("view_tabs").exact_size(ROW_H).show_separator_line(false).frame(frame).show(ui, |ui| {
            let row = ui.max_rect();
            let strip = Rect::from_min_max(pos2(row.left() + MARGIN, row.top()), pos2((row.right() - MARGIN).max(row.left() + MARGIN), row.bottom()));
            let mut child = ui.new_child(UiBuilder::new().max_rect(strip));
            child.set_clip_rect(strip);
            self.view_tab_strip(&mut child, &t, strip);
        });
        let rect = panel.response.rect;
        ui.painter().hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, t.separator));
    }

    /// The tabs of the views, each with the name it fits to its room.
    fn view_tab_list(&self, ui: &Ui, font: &FontId) -> Vec<Tab> {
        let room = TAB_MAX_W - NAME_PAD - CROSS_W;
        let ids: Vec<ViewId> = self.ui.drawing_views.ids().collect();
        ids.into_iter()
            .filter_map(|id| {
                let (name, suffix) = self.view_title_parts(id)?;
                let shown = names::fit(&name, &suffix, room, |text| text_width(ui, text, font));
                let width = (text_width(ui, &shown, font) + NAME_PAD + CROSS_W).min(TAB_MAX_W);
                Some(Tab { id, title: format!("{name}{suffix}"), shown, width })
            })
            .collect()
    }

    fn view_tab_strip(&mut self, ui: &mut Ui, t: &Tokens, area: Rect) {
        let font = theme::font(size::BAR);
        let active = self.ui.drawing_views.active();
        let tabs = self.view_tab_list(ui, &font);
        let total = tabs.iter().map(|tab| tab.width + GAP).sum::<f32>();
        egui::ScrollArea::horizontal()
            .id_salt("view_tab_scroll")
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let (strip, _) = ui.allocate_exact_size(vec2(total.max(area.width()), area.height()), Sense::hover());
                let mut x = strip.left();
                for tab in &tabs {
                    let tab_rect = Rect::from_min_size(pos2(x, strip.top() + 3.0), vec2(tab.width, strip.height() - 3.0));
                    x += tab.width + GAP;
                    self.view_tab(ui, t, &font, tab, tab_rect, tab.id == active);
                }
            });
    }

    /// One tab and its cross. A press on the tab shows its view, and a press on the cross closes it.
    fn view_tab(&mut self, ui: &mut Ui, t: &Tokens, font: &FontId, tab: &Tab, rect: Rect, active: bool) {
        let cross = Rect::from_min_max(pos2(rect.right() - CROSS_W, rect.top()), rect.max);
        let body = Rect::from_min_max(rect.min, pos2(cross.left(), rect.bottom()));
        let id = tab.id;
        let resp = ui.interact(body, ui.scope_id().with(("view_tab", id)), Sense::click());
        resp.widget_info(|| WidgetInfo::selected(Role::Tab, true, active, &tab.title));
        let close = ui.interact(cross, ui.scope_id().with(("view_tab_close", id)), Sense::click());
        widgets::name_button(&close, true, &format!("Close {}", tab.title));
        self.note(format!("view-tab.{id}"), body, true);
        self.note(format!("view-tab.{id}.close"), cross, true);
        paint_tab(ui, t, rect, &tab.shown, active, resp.hovered() || close.hovered(), font);
        paint_cross(ui, t, cross, close.hovered());
        // Brought into view once, when the view in front changes: a scroll asked for every frame can ask for what a narrow row can never give.
        if active && self.ui.drawing_views.scrolled_to != Some(id) {
            self.ui.drawing_views.scrolled_to = Some(id);
            ui.scroll_to_rect(rect, None);
        }
        let resp = resp.screen_tip(tab.title.clone());
        let close = close.screen_tip(format!("Close {}", tab.title));
        if close.clicked() {
            self.run_view_control("window.closeView", id);
        } else if resp.clicked() {
            self.run_view_control("window.showView", id);
        }
    }

    /// Runs a command of the views for the view `id` from a press, and says in the status bar why it could not run.
    fn run_view_control(&mut self, command: &str, id: ViewId) {
        if let Err(error) = self.execute(command, &serde_json::json!({"view": id})) {
            self.set_notice(&error.to_string());
        }
    }
}

/// A tab's fill and name: the tab in front has the ribbon's fill and its normal text, the others the dim text and a tint under the pointer.
fn paint_tab(ui: &Ui, t: &Tokens, rect: Rect, text: &str, active: bool, hovered: bool, font: &FontId) {
    let painter = ui.painter();
    let round = CornerRadius { nw: 4, ne: 4, sw: 0, se: 0 };
    if active {
        painter.rect_filled(rect, round, t.ribbon_fill);
        painter.rect_stroke(rect, round, Stroke::new(1.0, t.ribbon_border), egui::StrokeKind::Inside);
    } else if hovered {
        painter.rect_filled(rect, round, t.top_bar_hover);
    }
    let clip = painter.with_clip_rect(Rect::from_min_max(rect.min, pos2(rect.right() - CROSS_W, rect.bottom())));
    clip.text(pos2(rect.left() + NAME_PAD, rect.center().y), Align2::LEFT_CENTER, text, font.clone(), if active { t.text } else { t.text_dim });
}

/// The cross of a tab, with a tint behind it under the pointer.
fn paint_cross(ui: &Ui, t: &Tokens, rect: Rect, hovered: bool) {
    let c = rect.center();
    let painter = ui.painter();
    if hovered {
        painter.rect_filled(Rect::from_center_size(c, vec2(18.0, 18.0)), 3.0, t.hover);
    }
    let stroke = Stroke::new(1.25, t.text_dim);
    painter.line_segment([c + vec2(-3.5, -3.5), c + vec2(3.5, 3.5)], stroke);
    painter.line_segment([c + vec2(-3.5, 3.5), c + vec2(3.5, -3.5)], stroke);
}
