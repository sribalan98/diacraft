//! The red wavy line under a marked word: where it runs on the editor's galley and how it is drawn.
//!
//! The line goes row by row under the word's glyphs, so that a word wrapped onto two rows has two, and a right-to-left row is marked where its letters are on screen.
//! At most [`MAX_MARKS`] words and [`MAX_WAVE_SEGMENTS`] segments are drawn in a frame.

use std::ops::Range;

use egui::{Color32, Galley, Pos2, Rect, Shape, Stroke, Vec2, pos2, vec2};

/// The length of one wave.
pub(crate) const WAVE_PERIOD: f32 = 4.0;
/// How far a wave runs from its top to its bottom.
pub(crate) const WAVE_HEIGHT: f32 = 1.5;
/// The width of the line.
const WAVE_STROKE: f32 = 1.0;
/// The most words marked in a frame.
pub(crate) const MAX_MARKS: usize = 4_096;
/// The most segments of the waves of a frame.
pub(crate) const MAX_WAVE_SEGMENTS: usize = 20_000;
/// The share of a row's height its baseline is down from its top (three quarters).
const BASELINE: f32 = 0.75;
/// The least room between the baseline and the line, and the share of the row's height it is when that is more.
const UNDER: f32 = 2.0;
const UNDER_SHARE: f32 = 0.08;

/// A mark while its glyphs are walked: its place in `words`, the character it ends at, and the spans of the row being walked.
struct MarkWalk {
    order: usize,
    end: usize,
    spans: Vec<(f32, f32)>,
}

/// The boxes of the spans `spans` of one row, from `top` to `bottom`: each cluster joined within half a point.
fn joined_rects(spans: &mut [(f32, f32)], top: f32, bottom: f32) -> Vec<Rect> {
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = Vec::new();
    let mut joined: Option<(f32, f32)> = None;
    for &(left, right) in spans.iter() {
        match joined {
            Some((from, to)) if left <= to + 0.5 => joined = Some((from, to.max(right))),
            Some((from, to)) => {
                out.push(Rect::from_min_max(pos2(from, top), pos2(to, bottom)));
                joined = Some((left, right));
            }
            None => joined = Some((left, right)),
        }
    }
    if let Some((from, to)) = joined {
        out.push(Rect::from_min_max(pos2(from, top), pos2(to, bottom)));
    }
    out
}

/// The boxes of the characters `chars` of `galley`, in the galley's frame: one a row or more, each the stretch of the row the word covers, as tall as the row.
pub(crate) fn word_rects(galley: &Galley, chars: &Range<usize>) -> Vec<Rect> {
    let mut out = Vec::new();
    let mut index = 0usize;
    for row in &galley.rows {
        let mut spans: Vec<(f32, f32)> = Vec::new();
        for glyph in &row.row.glyphs {
            crate::work::count(|w| w.marks_painted += 1);
            if chars.contains(&index) && glyph.advance_width > 0.0 {
                let left = row.pos.x + glyph.pos.x;
                spans.push((left, left + glyph.advance_width));
            }
            index += 1;
        }
        index += usize::from(row.ends_with_newline);
        let (top, bottom) = (row.pos.y, row.pos.y + row.row.size.y);
        out.extend(joined_rects(&mut spans, top, bottom));
    }
    out
}

/// The height the middle of the wave under a word's box runs at: just under its baseline.
fn wave_height_in(word: Rect) -> f32 {
    word.top() + word.height() * BASELINE + UNDER.max(word.height() * UNDER_SHARE)
}

/// The points of a wave from `left` to `right` about the height `y`, at most `most` segments of it: empty for a stretch with no width.
pub(crate) fn wave(left: f32, right: f32, y: f32, most: usize) -> Vec<Pos2> {
    let half = WAVE_PERIOD / 2.0;
    if !(left.is_finite() && right.is_finite() && y.is_finite() && right > left) || most == 0 {
        return Vec::new();
    }
    // The count of half waves, capped before anything is made.
    let segments = ((right - left) / half).ceil().min(most as f32) as usize;
    let mut points = Vec::with_capacity(segments + 1);
    for i in 0..=segments {
        let x = (left + i as f32 * half).min(right);
        let up = if i % 2 == 0 { -1.0 } else { 1.0 };
        points.push(pos2(x, y + up * WAVE_HEIGHT / 2.0));
    }
    points
}

/// Adds the wave under `rect`, if `left` segments are not spent, taking its segments from `left`.
fn add_wave(out: &mut Vec<(usize, Shape)>, order: usize, rect: Rect, offset: Vec2, color: Color32, left: &mut usize) {
    let word = rect.translate(offset);
    let points = wave(word.left(), word.right(), wave_height_in(word), *left);
    if points.len() < 2 {
        return;
    }
    *left -= points.len() - 1;
    out.push((order, Shape::line(points, Stroke::new(WAVE_STROKE, color))));
}

/// Adds the waves under the boxes of `spans` on one row, stopping when the segment budget is spent.
fn add_row(
    out: &mut Vec<(usize, Shape)>,
    order: usize,
    spans: &mut [(f32, f32)],
    (top, bottom): (f32, f32),
    offset: Vec2,
    color: Color32,
    left: &mut usize,
) {
    for rect in joined_rects(spans, top, bottom) {
        add_wave(out, order, rect, offset, color, left);
        if *left == 0 {
            return;
        }
    }
}

/// The lines under the words `words` (ranges of the characters) of `galley`, whose frame starts at `at`, in `color`.
pub(crate) fn shapes(galley: &Galley, at: Pos2, words: &[Range<usize>], color: Color32) -> Vec<Shape> {
    let offset: Vec2 = vec2(at.x, at.y);
    let mut marks: Vec<(usize, Range<usize>)> =
        words.iter().take(MAX_MARKS).cloned().enumerate().filter(|(_, chars)| chars.start < chars.end).collect();
    if marks.is_empty() {
        return Vec::new();
    }
    marks.sort_by(|a, b| a.1.start.cmp(&b.1.start).then_with(|| a.1.end.cmp(&b.1.end)).then_with(|| a.0.cmp(&b.0)));
    let mut left = MAX_WAVE_SEGMENTS;
    let mut out: Vec<(usize, Shape)> = Vec::new();
    let mut active: Vec<MarkWalk> = Vec::new();
    let mut next = 0usize;
    let mut index = 0usize;
    'rows: for row in &galley.rows {
        let (top, bottom) = (row.pos.y, row.pos.y + row.row.size.y);
        for glyph in &row.row.glyphs {
            while next < marks.len() && marks[next].1.start <= index {
                let (order, chars) = &marks[next];
                active.push(MarkWalk { order: *order, end: chars.end, spans: Vec::new() });
                next += 1;
            }
            let mut i = 0;
            while i < active.len() {
                if index >= active[i].end {
                    let mut done = active.remove(i);
                    add_row(&mut out, done.order, &mut done.spans, (top, bottom), offset, color, &mut left);
                    if left == 0 {
                        break 'rows;
                    }
                } else {
                    if glyph.advance_width > 0.0 {
                        let start = row.pos.x + glyph.pos.x;
                        active[i].spans.push((start, start + glyph.advance_width));
                    }
                    i += 1;
                }
            }
            if next >= marks.len() && active.is_empty() {
                break;
            }
            crate::work::count(|w| w.marks_painted += 1);
            index += 1;
        }
        for walk in &mut active {
            if !walk.spans.is_empty() {
                let mut spans = std::mem::take(&mut walk.spans);
                add_row(&mut out, walk.order, &mut spans, (top, bottom), offset, color, &mut left);
                if left == 0 {
                    break 'rows;
                }
            }
        }
        index += usize::from(row.ends_with_newline);
        if next >= marks.len() && active.is_empty() {
            break 'rows;
        }
    }
    out.sort_by_key(|(order, _)| *order);
    out.into_iter().map(|(_, shape)| shape).collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/proof/squiggle/tests.rs"]
mod tests;
