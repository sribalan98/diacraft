//! Pan & Zoom: a small picture of the page with a rectangle for the part of it the drawing area shows.
//!
//! The rectangle is the view. Dragging it pans (`view.pan`), a press on the page outside it centres the view there, a corner dragged zooms about
//! its middle (`view.zoom`), and the slider sets the zoom: the window commands the wheel and the status bar send, and no drawing changes. The
//! picture shows the shapes' outlines from the editing scene, not the rendered page, since a render job for a few dozen pixels would come each
//! time a shape moves. It reaches a fifth of the page's size past the paper on every side, and a larger rectangle is cut at its edge. The work
//! is bounded (`thumb.rs`, counted by tests through `test_support/work.rs`): the outlines are made once for each revision of the drawing, every
//! shape has its box first, and what the budget has over is shared among the shapes as detail; the pane says how many are simplified or left out.

mod map;
mod thumb;

pub(super) use map::Map;
pub(crate) use thumb::Thumb;

use std::collections::HashSet;

use egui::{CornerRadius, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, pos2, vec2};
use serde_json::json;

use crate::app::DiacraftApp;
use crate::canvas::view::{self, MAX_TOP, MIN_ZOOM, POINTS_PER_INCH, View};
use crate::help::ScreenTips as _;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::tip;
use crate::work;

/// How near a press must be to a corner of the rectangle to take it, in points.
const GRAB: f32 = 8.0;

/// The selection as a set, kept while the selection is the same.
#[derive(Debug, Default)]
struct SelectedSet {
    ids: Vec<u32>,
    set: HashSet<u32>,
}

/// What a drag in the picture has hold of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Grab {
    /// The inside of the rectangle (or the page, which first centres the view there): the view moves.
    Move,
    /// A corner of the rectangle: the view zooms.
    Corner,
}

/// What Pan & Zoom keeps between frames.
#[derive(Default)]
pub(crate) struct PanZoomState {
    grab: Option<Grab>,
    /// Where in the rectangle the drag took hold, from its middle: the rectangle follows the pointer by this, so that it does not jump to the pointer and
    /// does not lose the distance the pointer went before the drag began.
    offset: egui::Vec2,
    /// The picture's lines, made again when the drawing changes.
    thumb: Option<Thumb>,
    selected: SelectedSet,
}

impl PanZoomState {
    /// A drawing replaced the open one: the picture of the old one is not shown for the new, and a drag of the old one is over.
    pub(crate) fn forget_picture(&mut self) {
        self.thumb = None;
        self.selected = SelectedSet::default();
        self.grab = None;
    }
}

impl DiacraftApp {
    pub(super) fn pan_zoom_body(&mut self, ui: &mut Ui, t: &Tokens, _body: Rect) {
        let Some(page) = self.current_page() else {
            ui.add(egui::Label::new(egui::RichText::new("No drawing open.").font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
            return;
        };
        let page_size = self.current_page_size();
        let area = self.ui.canvas_rect;
        let view = self.ui.views.get(&page).copied().or_else(|| area.map(|a| View::fit_page(a, page_size)));
        let room = ui.available_width();
        let Some(map) = Map::new(page_size, room, ui.cursor().min) else {
            ui.label("The pane is too narrow.");
            return;
        };
        let (rect, resp) = ui.allocate_exact_size(map.thumb.size(), Sense::click_and_drag());
        let map = Map { thumb: rect, ..map };
        let enabled = view.is_some() && area.is_some();
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, "Page picture with the view rectangle"));
        self.note("pane.pan_zoom.thumb", rect, enabled);
        let shown = view.zip(area).map(|(view, area)| map.view_rect(&view, area));
        self.paint_thumb(ui, t, &map, page, page_size, shown);
        if let (Some(view), Some(area), Some(shown)) = (view, area, shown) {
            self.paint_view_rect(ui, t, &map, shown);
            self.pan_zoom_drag(ui, &resp, &map, &view, area, shown);
        }
        // When the picture is not the whole of the drawing, it says so under itself.
        let words = self.ui.panes.pan_zoom.thumb.as_ref().and_then(Thumb::words);
        if let Some(words) = words {
            ui.add_space(2.0);
            let r = ui.add(egui::Label::new(egui::RichText::new(&words).font(theme::font(size::LABEL - 1.0)).color(t.text_dim)).wrap());
            self.note("pane.pan_zoom.note", r.rect, false);
        }
        ui.add_space(8.0);
        self.zoom_row(ui, t);
    }

    /// The paper, the part in view tinted under the outlines of the shapes, and the outlines.
    fn paint_thumb(&mut self, ui: &mut Ui, t: &Tokens, map: &Map, page: u32, page_size: (f64, f64), shown: Option<Rect>) {
        self.ensure_scene(page);
        let painter = ui.painter_at(map.thumb);
        painter.rect_filled(map.thumb, CornerRadius::ZERO, t.canvas_fill);
        let paper = Rect::from_two_pos(map.thumb_point((0.0, page_size.1)), map.thumb_point((page_size.0, 0.0)));
        painter.rect_filled(paper, CornerRadius::ZERO, t.page_fill);
        painter.rect_stroke(paper, CornerRadius::ZERO, Stroke::new(1.0, t.page_border), StrokeKind::Outside);
        if let Some(cut) = shown.map(|r| r.intersect(map.thumb)).filter(|r| r.width() > 0.0 && r.height() > 0.0) {
            painter.rect_filled(cut, CornerRadius::ZERO, t.accent_soft);
        }
        // The lines are made again only when the scene is another: another page, another revision of the drawing.
        let generation = self.ui.generation;
        let current = self.ui.edit.scene().map(|s| (generation, s.page, s.revision, s.items.len()));
        if current.is_some() && self.ui.panes.pan_zoom.thumb.as_ref().map(|t| t.key) != current {
            self.ui.panes.pan_zoom.thumb = self.ui.edit.scene().map(|scene| Thumb::build(scene, generation));
            work::count(|w| {
                w.thumb_builds += 1;
                w.thumb_points = self.ui.panes.pan_zoom.thumb.as_ref().map_or(0, |t| t.points);
                w.thumb_simplified = self.ui.panes.pan_zoom.thumb.as_ref().map_or(0, |t| t.simplified);
                w.thumb_left_out = self.ui.panes.pan_zoom.thumb.as_ref().map_or(0, |t| t.left_out);
            });
        }
        let selection = self.ui.edit.selection();
        if self.ui.panes.pan_zoom.selected.ids != selection {
            self.ui.panes.pan_zoom.selected = SelectedSet { ids: selection.to_vec(), set: selection.iter().copied().collect() };
        }
        let mut painted = 0;
        if let Some(thumb) = &self.ui.panes.pan_zoom.thumb {
            let (plain, chosen) = (Stroke::new(1.0, t.text_dim), Stroke::new(1.5, t.accent));
            for line in &thumb.lines {
                let stroke = if self.ui.panes.pan_zoom.selected.set.contains(&line.id) { chosen } else { plain };
                let points: Vec<Pos2> = line.points.iter().map(|p| map.thumb_point(*p)).filter(|p| p.x.is_finite() && p.y.is_finite()).collect();
                painted += points.len();
                if points.len() >= 2 {
                    painter.add(Shape::line(points, stroke));
                }
            }
        }
        work::count(|w| w.thumb_painted = painted);
        painter.rect_stroke(map.thumb, CornerRadius::ZERO, Stroke::new(1.0, t.input_border), StrokeKind::Inside);
    }

    /// The rectangle of the view, with a handle at each corner that is in the picture.
    fn paint_view_rect(&mut self, ui: &mut Ui, t: &Tokens, map: &Map, shown: Rect) {
        let painter = ui.painter_at(map.thumb);
        painter.rect_stroke(shown, CornerRadius::ZERO, Stroke::new(1.5, t.accent), StrokeKind::Inside);
        self.note("pane.pan_zoom.view", shown, true);
        for corner in corners(shown) {
            if map.thumb.contains(corner) {
                let handle = Rect::from_center_size(corner, vec2(6.0, 6.0));
                painter.rect_filled(handle, CornerRadius::ZERO, t.handle_fill);
                painter.rect_stroke(handle, CornerRadius::ZERO, Stroke::new(1.0, t.accent), StrokeKind::Inside);
            }
        }
    }

    /// Reads the drag in the picture and sends `view.pan` or `view.zoom`.
    fn pan_zoom_drag(&mut self, ui: &mut Ui, resp: &egui::Response, map: &Map, view: &View, area: Rect, shown: Rect) {
        let near_corner = |p: Pos2| corners(shown).iter().any(|c| c.distance(p) <= GRAB);
        if resp.drag_started()
            && let Some(p) = ui.input(|i| i.pointer.press_origin())
        {
            let corner = near_corner(p);
            self.ui.panes.pan_zoom.grab = Some(if corner { Grab::Corner } else { Grab::Move });
            // A press inside the rectangle holds it where it was pressed; a press outside brings the middle of the view to the pointer.
            self.ui.panes.pan_zoom.offset = if !corner && shown.contains(p) { p - shown.center() } else { egui::Vec2::ZERO };
        }
        if resp.hovered()
            && let Some(p) = ui.input(|i| i.pointer.hover_pos())
        {
            let icon = if near_corner(p) {
                egui::CursorIcon::ResizeNwSe
            } else if shown.contains(p) {
                egui::CursorIcon::Grab
            } else {
                egui::CursorIcon::PointingHand
            };
            ui.ctx().set_cursor_icon(icon);
        }
        if resp.dragged() {
            match self.ui.panes.pan_zoom.grab {
                Some(Grab::Move) => {
                    if let Some(p) = resp.interact_pointer_pos() {
                        let by = p - self.ui.panes.pan_zoom.offset - shown.center();
                        if by.length() > 0.01 {
                            self.pan_view(pan_for(view, map, by));
                        }
                    }
                }
                Some(Grab::Corner) => {
                    if let Some(p) = resp.interact_pointer_pos()
                        && let Some(zoom) = zoom_for(map, area, p - shown.center())
                        && (zoom - view.zoom).abs() > 1e-6
                    {
                        let _ = self.execute("view.zoom", &json!({ "percent": zoom * 100.0 }));
                    }
                }
                None => {}
            }
        }
        if resp.drag_stopped() {
            self.ui.panes.pan_zoom.grab = None;
        }
        if resp.clicked()
            && let Some(p) = resp.interact_pointer_pos()
            && !near_corner(p)
        {
            self.pan_view(pan_for(view, map, p - shown.center()));
        }
    }

    fn pan_view(&mut self, by: (f64, f64)) {
        if by.0.is_finite() && by.1.is_finite() {
            let _ = self.execute("view.pan", &json!({ "dx": by.0, "dy": by.1 }));
        }
    }

    /// The zoom, in words and as a slider (the same track as the status bar's).
    fn zoom_row(&mut self, ui: &mut Ui, t: &Tokens) {
        let enabled = self.command_enabled("view.zoom").is_ok();
        let zoom = self.zoom();
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(vec2(super::fields::LABEL_W, 22.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.set_min_size(vec2(super::fields::LABEL_W, 22.0));
                ui.label(egui::RichText::new("Zoom").font(theme::font(size::LABEL)).color(if enabled { t.text } else { t.text_disabled }));
            });
            ui.label(egui::RichText::new(format!("{:.0}%", zoom * 100.0)).font(theme::font(size::LABEL)).color(t.text));
        });
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), if enabled { Sense::click_and_drag() } else { Sense::hover() });
        let percent = zoom * 100.0;
        resp.widget_info(|| egui::WidgetInfo::drag_value(enabled, percent));
        let track = Rect::from_min_max(pos2(r.left() + 7.0, r.center().y - 1.5), pos2(r.right() - 7.0, r.center().y + 1.5));
        if enabled
            && (resp.dragged() || resp.clicked())
            && let Some(p) = resp.interact_pointer_pos()
        {
            // The status bar's mapping (`view::slider_zoom`, observed for that slider: 10% to 400% in two halves meeting at 100%); this pane's own slider was
            // not observed, so it takes the same.
            let f = f64::from(((p.x - track.left()) / track.width()).clamp(0.0, 1.0));
            let target = view::slider_zoom(f) * 100.0;
            if (target - percent).abs() > 1e-6 {
                let _ = self.execute("view.zoom", &json!({ "percent": target }));
            }
        }
        let painter = ui.painter();
        painter.rect_filled(track, CornerRadius::same(2), t.input_border);
        let f = view::slider_place(zoom) as f32;
        let x = track.left() + f * track.width();
        painter.rect_filled(
            Rect::from_min_max(track.min, pos2(x, track.max.y)),
            CornerRadius::same(2),
            if enabled { t.accent } else { t.text_disabled },
        );
        painter.circle(
            pos2(x, r.center().y),
            6.0,
            if enabled { t.page_fill } else { t.icon_fill_disabled },
            Stroke::new(1.5, if enabled { t.accent } else { t.text_disabled }),
        );
        self.note("pane.pan_zoom.slider", r, enabled);
        resp.screen_tip(tip("Zoom", enabled));
    }
}

/// What `view.pan` is to be told (screen points, to the right and down) to bring the middle of the view `by` picture points towards the right and down. The page
/// moves the other way, so both are negative (`View::pan_by`).
pub(super) fn pan_for(view: &View, map: &Map, by: egui::Vec2) -> (f64, f64) {
    let s = view.scale() / map.k;
    (-f64::from(by.x) * s, -f64::from(by.y) * s)
}

/// The zoom (a fraction) at which the drawing area `area` shows what a rectangle with half-sizes `half` (picture points) holds, whose shape is the area's:
/// the larger of the two sizes is taken, so the pointer keeps the corner on or outside the rectangle. `None` for a rectangle of no size or no number.
pub(super) fn zoom_for(map: &Map, area: Rect, half: egui::Vec2) -> Option<f64> {
    if !(half.x.is_finite() && half.y.is_finite()) {
        return None;
    }
    let aspect = f64::from(area.width()) / f64::from(area.height().max(1.0));
    let half_w = f64::from(half.x.abs()).max(f64::from(half.y.abs()) * aspect) / map.k;
    let width_in = half_w * 2.0;
    if !(width_in.is_finite() && width_in > 1e-6) {
        return None;
    }
    let zoom = f64::from(area.width()) / (width_in * POINTS_PER_INCH);
    // The view holds it to the page's top (`View::zoom_about`).
    zoom.is_finite().then_some(zoom.clamp(MIN_ZOOM, MAX_TOP))
}

fn corners(r: Rect) -> [Pos2; 4] {
    [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()]
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/panes/pan_zoom/tests.rs"]
mod tests;
