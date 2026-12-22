//! The sheet's own scroll: the lines on view and the scroll bar, which are **not an `egui::ScrollArea`** that holds every line.
//!
//! A section of 31,273 rows is 31,273 lines, and a sheet may list a million: an `f32` loses whole points past 16,777,216, and a million lines of 22 points are 22 million. So the
//! position is two integers, **the line at the top and how far into it the view is, in sixteenths of a point**, and the scroll bar maps its thumb to a line number with `f64`.
//! The idea, the scroll bar of a list too long for a `ScrollArea` (its thumb, the drag by the thumb's travel, a press in the track a page at a time), is that of the grid of
//! GridCraft (`crates/ui-egui/src/grid/show.rs`, `vertical_scrollbar`; `docs/provenance.md`); the code is written for lines of a sheet.
//!
//! The functions of integers are the ones a proof can check (`visible_lines`, `Scroll::by`, `max_first`): each is held by a test and total (no overflow and no panic for any input).

use egui::{Id, Rect, Response, Role, Sense, Ui, WidgetInfo, pos2, vec2};

use crate::window::theme::Tokens;

/// How many of the units of the integer scroll make a point: sixteenths of a point.
pub(crate) const SIXTEENTHS: u32 = 16;

/// The least a scroll bar's thumb is long, in points, so that it can be taken.
const THUMB_MIN: f32 = 24.0;

/// A position in a list of lines: the line at the top, and how far the view is into it, in sixteenths of a point (always less than a line).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Scroll {
    pub first: u64,
    pub offset: u32,
}

impl Scroll {
    /// The scroll at the top of line `line`, no further.
    pub fn at(line: u64) -> Scroll {
        Scroll { first: line, offset: 0 }
    }

    /// The scroll moved by `delta` sixteenths of a point (positive: down), a line being `line_h` tall, and kept between the first line and `max_first`.
    pub fn by(self, delta: i64, line_h: u32, max_first: u64) -> Scroll {
        let line_h = i128::from(line_h.max(1));
        let at = i128::from(self.first) * line_h + i128::from(self.offset);
        let end = i128::from(max_first) * line_h;
        let next = (at + i128::from(delta)).clamp(0, end);
        Scroll { first: u64::try_from(next / line_h).unwrap_or(max_first), offset: u32::try_from(next % line_h).unwrap_or(0) }
    }

    /// The scroll with no more than `max_first` lines above it, and the part of a line given up when the last page is at the bottom.
    pub fn clamped(self, max_first: u64) -> Scroll {
        if self.first >= max_first { Scroll { first: max_first, offset: 0 } } else { self }
    }

    /// The position as a number of lines, with the part of one.
    pub(crate) fn as_lines(self, line_h: u32) -> f64 {
        self.first as f64 + f64::from(self.offset) / f64::from(line_h.max(1))
    }

    /// The scroll at `lines` lines from the top, kept between 0 and `max_first`. A position that is not a number is the top.
    pub(crate) fn from_lines(lines: f64, line_h: u32, max_first: u64) -> Scroll {
        if !lines.is_finite() || lines <= 0.0 {
            return Scroll::default();
        }
        let line_h = u32::max(line_h, 1);
        let whole = lines.floor();
        let first = if whole >= max_first as f64 { max_first } else { whole as u64 };
        let offset = ((lines - whole) * f64::from(line_h)).round() as u32;
        Scroll { first, offset: offset.min(line_h - 1) }.clamped(max_first)
    }
}

/// The lines on view: from `first`, the view `height` tall, `offset` of its first line above its top edge, a line `line_h` tall; all in sixteenths of a point. → `(start, end)`,
/// the lines from `start` up to but not counting `end`: at most `total` and never more than the lines that fit, with the partly seen ones at the top and the bottom.
pub(crate) fn visible_lines(first: u64, offset: u32, height: u32, line_h: u32, total: u64) -> (u64, u64) {
    let start = first.min(total);
    let line_h = u64::from(line_h.max(1));
    let fit = (u64::from(height) + u64::from(offset)).div_ceil(line_h);
    (start, start.saturating_add(fit).min(total))
}

/// The most the top line of a list of `total` lines can be, when `page` lines show: the last page ends at the bottom.
pub(crate) fn max_first(total: u64, page: u64) -> u64 {
    total.saturating_sub(page)
}

/// How long the thumb of a scroll bar is, and how far from the top of the track: for a list of `total` units of which `page` show, now at `pos` units from the top, along a track of
/// `track` points. The thumb is at least [`THUMB_MIN`] points (or the whole track when that is shorter) and the whole track when everything shows. Finite for any finite input.
pub fn thumb(track: f32, total: f64, page: f64, pos: f64) -> (f32, f32) {
    let track = if track.is_finite() { track.max(0.0) } else { 0.0 };
    if !(total.is_finite() && page.is_finite() && pos.is_finite()) || total <= 0.0 || page >= total {
        return (0.0, track);
    }
    let len = (f64::from(track) * page.max(0.0) / total) as f32;
    let len = len.clamp(THUMB_MIN.min(track), track);
    let room = f64::from(track - len);
    let reach = (pos / (total - page).max(f64::MIN_POSITIVE)).clamp(0.0, 1.0);
    ((room * reach) as f32, len)
}

/// A scroll bar in `track`, vertical or horizontal, for a list of `total` units of which `page` show, now at `pos`. → where it is after this frame's press, drag or wheel, in the same
/// units. The thumb is dragged by its travel, a press in the track above or below it moves a page, and the wheel moves `wheel` units for a point of delta (the caller says it, as the
/// list knows what its unit is). **The bar is named for assistive technology** and draws nothing when everything shows.
pub fn scroll_bar(ui: &mut Ui, id: Id, track: Rect, vertical: bool, list: (f64, f64, f64), name: &str, t: &Tokens) -> (f64, Response) {
    let (total, page, pos) = list;
    let along = if vertical { track.height() } else { track.width() };
    let resp = ui.interact(track, id, Sense::click_and_drag());
    resp.widget_info(|| WidgetInfo::labeled(Role::ScrollBar, true, name));
    if total <= page || along <= 0.0 {
        return (pos, resp);
    }
    let (offset, len) = thumb(along, total, page, pos);
    let thumb_rect = if vertical {
        Rect::from_min_size(pos2(track.left() + 3.0, track.top() + offset), vec2((track.width() - 6.0).max(1.0), len))
    } else {
        Rect::from_min_size(pos2(track.left() + offset, track.top() + 3.0), vec2(len, (track.height() - 6.0).max(1.0)))
    };
    ui.painter().rect_filled(track, 0.0, t.panel_header_fill);
    ui.painter().rect_filled(thumb_rect, 4.0, if resp.hovered() || resp.dragged() { t.text_dim } else { t.text_disabled });
    let travel = f64::from(along - len);
    let reach = (total - page).max(0.0);
    let mut next = pos;
    if resp.dragged() && travel > 0.0 {
        let delta = if vertical { resp.drag_delta().y } else { resp.drag_delta().x };
        next += f64::from(delta) / travel * reach;
    } else if resp.clicked()
        && let Some(p) = resp.interact_pointer_pos()
    {
        let (at, from, to) = if vertical { (p.y, thumb_rect.top(), thumb_rect.bottom()) } else { (p.x, thumb_rect.left(), thumb_rect.right()) };
        if at < from {
            next -= page;
        } else if at > to {
            next += page;
        }
    }
    (next.clamp(0.0, reach), resp)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/sheet/scroll/tests.rs"]
mod tests;
