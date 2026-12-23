//! One page tab's paint: its ground and its cut name.

use egui::{Align2, CornerRadius, FontId, Rect, Response, Stroke, Ui, pos2, vec2};

use crate::window::theme::Tokens;

/// The tab a page tab paints: its name, state, response and font.
pub(super) struct TabLook<'a> {
    pub(super) name: &'a str,
    pub(super) active: bool,
    pub(super) lifted: bool,
    pub(super) resp: &'a Response,
    pub(super) font: &'a FontId,
}

pub(super) fn paint_tab(ui: &Ui, t: &Tokens, r: Rect, tab: TabLook<'_>) {
    let TabLook { name, active, lifted, resp, font } = tab;
    let painter = ui.painter();
    let round = CornerRadius { nw: 0, ne: 0, sw: 4, se: 4 };
    if lifted {
        painter.rect_filled(r, round, t.accent_soft);
        painter.rect_stroke(r, round, Stroke::new(1.0, t.accent), egui::StrokeKind::Inside);
    } else if active {
        painter.rect_filled(r, round, t.ribbon_fill);
        painter.rect_stroke(r, round, Stroke::new(1.0, t.ribbon_border), egui::StrokeKind::Inside);
        painter.rect_filled(Rect::from_min_size(r.left_top() + vec2(1.0, -1.0), vec2(r.width() - 2.0, 2.0)), 0.0, t.ribbon_fill);
    } else if resp.hovered() {
        painter.rect_filled(r, round, t.top_bar_hover);
    }
    let clip = painter.with_clip_rect(r.shrink2(vec2(4.0, 0.0)));
    clip.text(pos2(r.left() + 13.0, r.center().y), Align2::LEFT_CENTER, name, font.clone(), if active { t.text } else { t.text_dim });
}
