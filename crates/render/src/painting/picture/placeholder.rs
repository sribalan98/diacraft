//! The placeholder of an object DiaCraft cannot draw.
//!
//! A reader that finds an object it cannot draw (a table, an embedded object, a 3-D scene, a dimension line, ...) and has no picture of it
//! makes a `Foreign` shape on its frame with no picture and a `User` row `ODFObject` ([`MARKER_ROW`]) whose `Value` names the object. Such a
//! shape is drawn as its frame's outline, a pale fill, a cross and the label, and the frame notes [`SkipKind::ObjectPlaceholder`], so that a
//! person is told the box is a stand-in and what for. The box is the frame, `Width` by `Height`, moving, turning and flipping with the
//! shape; a frame of no size draws nothing and says nothing, and one of no height or no width is the line it stands for. The
//! label is cut at [`MOST_LABEL_CHARS`] characters and sized by [`label_size`], between [`LABEL_MIN_SIZE`] and [`LABEL_MAX_SIZE`].

use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_doc::{CellAddr, RowKey, ShapeType};
use diacraft_text::{BlockFormat, CharFormat, ParaFormat, Run};
use kurbo::{Affine, BezPath, Point, Rect, Shape as _};

use crate::cells::read::Cx;
use crate::frames::frame::{Flips, Frame, ShapeCtx};
use crate::frames::skips::SkipKind;
use crate::painting::picture::foreign_of;
use crate::painting::target::{Paint, Refused, Target};

/// The pale grey a placeholder box is filled with (a picture that is not drawn, an object that cannot be).
const PLACEHOLDER_FILL: Rgba = Rgba::rgb(232, 232, 232);

/// The name of the `User` row that marks an object and names it.
pub(crate) const MARKER_ROW: &str = "ODFObject";

/// The most characters of a label that are drawn.
pub(crate) const MOST_LABEL_CHARS: usize = 64;

/// The largest size of the label's letters, in paper inches: a caption, whatever the size of the box.
pub(crate) const LABEL_MAX_SIZE: f64 = 0.14;

/// The smallest size a label is drawn at, in paper inches (four points): a frame that holds it only smaller has the box alone.
pub(crate) const LABEL_MIN_SIZE: f64 = 4.0 / 72.0;

/// How wide the letters of a label are on the whole, in ems: the size is chosen so that a label of this width fits the frame (a face with wider letters wraps
/// the label, and a word wider than the frame runs past it).
const LETTER_EMS: f64 = 0.6;

/// How much of the frame's height the letters may take, so that a label of two lines still fits.
const LABEL_SHARE_OF_HEIGHT: f64 = 0.3;

impl<T: Target> Frame<'_, '_, '_, T> {
    /// Draws the placeholder of the shape of `sc`, if it is an object with a label and no picture. `groups` are the flips of the groups above it, and `scale` is
    /// paper inches over the page's drawing units.
    pub(crate) fn draw_object_placeholder(&mut self, sc: &ShapeCtx<'_>, groups: Flips, scale: f64, who: &dyn Fn() -> String) {
        let cx = self.cx;
        let Some(shape) = cx.res.shape(&sc.at) else { return };
        if shape.kind != ShapeType::Foreign || foreign_of(self, sc).is_some_and(|f| f.picture.is_some()) {
            return;
        }
        let Some(label) = label_of(cx, sc) else { return };
        if self.speculative {
            // A label is laid out within budgets of its own and through the kept layouts, which serve the shapes in order.
            self.bail();
            return;
        }
        let (w, h) = (cx.num(&sc.sheet, "Width"), cx.num(&sc.sheet, "Height"));
        let sized = w.is_finite() && h.is_finite() && w >= 0.0 && h >= 0.0 && (w > 0.0 || h > 0.0);
        if !sized {
            return;
        }
        // The frame, and a margin round it for the stroke, which a frame of no height or width would otherwise clip away altogether: a fiftieth of an inch of
        // paper, which is `0.02 / scale` of the page's drawing units (`scale` is `Frame::page_scale`'s, finite and above 0).
        let pad = 0.02 / scale;
        let frame = Rect::new(0.0, 0.0, w, h);
        let clip = sc.to_paper * frame.inflate(pad, pad).to_path(0.1);
        match self.canvas.check(&clip, 0.0) {
            Ok(true) => {}
            Ok(false) => return,
            Err(Refused::OutOfRange) => {
                cx.note(SkipKind::OutOfRange, || format!("{}: an object's box", who()));
                return;
            }
        }
        cx.note(SkipKind::ObjectPlaceholder, || format!("{}: {label}", who()));
        self.placeholder(sc, frame, &clip, who);
        self.draw_label(sc, &label, (w, h), scale, groups, who);
    }

    /// A picture or an object that is not drawn: a pale box with a cross in it, our own art, so that a viewer sees something is there. A
    /// picture's box may be any size, so the box and the cross are brought within the coordinates the target takes, and cut by `clip`.
    pub(crate) fn placeholder(&mut self, sc: &ShapeCtx<'_>, box_local: Rect, clip: &BezPath, who: &dyn Fn() -> String) {
        let outline = sc.to_paper * box_local.to_path(0.1);
        let mut cross = BezPath::new();
        let corners = [(box_local.x0, box_local.y0), (box_local.x1, box_local.y1), (box_local.x0, box_local.y1), (box_local.x1, box_local.y0)];
        for pair in corners.chunks(2) {
            if let [a, b] = pair {
                cross.move_to(sc.to_paper * Point::new(a.0, a.1));
                cross.line_to(sc.to_paper * Point::new(b.0, b.1));
            }
        }
        // A hundredth of an inch, and no less than the narrowest stroke the target draws.
        let width = 0.01_f64.max(self.hairline());
        let margin_px = width * self.px_per_inch / 2.0 + 1.0;
        let within = |path: BezPath, stroke: bool| self.canvas.bring_in(path, stroke, margin_px).map(|found| found.map(|(path, _)| path));
        let (Ok(fill), Ok(edge), Ok(cross)) = (within(outline.clone(), false), within(outline, true), within(cross, true)) else {
            self.cx.note(SkipKind::OutOfRange, || format!("{}: the box of a picture", who()));
            return;
        };
        let stroke = kurbo::Stroke::new(width);
        self.canvas.push_clip(clip);
        if let Some(path) = fill {
            self.canvas.fill(&path, &Paint::Solid(PLACEHOLDER_FILL), false);
        }
        if let Some(path) = edge {
            self.canvas.stroke(&path, &stroke, &Paint::Solid(Rgba::rgb(150, 150, 150)));
        }
        if let Some(path) = cross {
            self.canvas.stroke(&path, &stroke, &Paint::Solid(Rgba::rgb(170, 170, 170)));
        }
        self.canvas.pop_clip();
    }

    /// The label, centred in the frame `(w, h)` (drawing units) in one size that fits it, never mirrored: the flips of the shape and of the
    /// groups above it are cancelled, as for text (`text.rs`). It is laid out once for each label and size, through the cache and the budgets
    /// the file's text uses. **A label the page has no budget for is left off without a note**, and so are the notes of its layout (a
    /// missing face): it is no text of the file's, and the box is the answer.
    fn draw_label(&mut self, sc: &ShapeCtx<'_>, label: &str, frame: (f64, f64), scale: f64, groups: Flips, who: &dyn Fn() -> String) {
        let (w, h) = frame;
        let (bw, bh) = (w * scale, h * scale);
        let chars = label.chars().count();
        let Some(size) = label_size(bw, bh, chars) else { return };
        let char_format = Arc::new(CharFormat { size, color: Rgba::rgb(90, 90, 90), ..CharFormat::default() });
        // Centred across and down in the frame: the defaults of the two formats (the centring is tested by where the label's ink lies).
        let para_format = Arc::new(ParaFormat::default());
        let runs = [Run::new(label, char_format, para_format)];
        // The label stands on a plate of the box's own fill, so that the cross does not run through the letters.
        let block = BlockFormat { height: (bh > 0.0).then_some(bh), background: Some((PLACEHOLDER_FILL, 0.0)), ..BlockFormat::default() };
        let Some(laid) = self.lay_out_label(&runs, &block, bw, chars) else { return };
        // The block's frame is paper inches with its origin at the lower left of the frame: back to the shape's units, and about the frame's middle the flips
        // of the shape and of the groups above it a second time, which is none: the label is never mirrored.
        let flipped = Flips::of(self.cx, &sc.sheet).then(groups);
        let (fx, fy) = (if flipped.x { -1.0 } else { 1.0 }, if flipped.y { -1.0 } else { 1.0 });
        let middle = (w / 2.0, h / 2.0);
        let to_paper = sc.to_paper
            * Affine::translate(middle)
            * Affine::scale_non_uniform(fx, fy)
            * Affine::translate((-middle.0, -middle.1))
            * Affine::scale(1.0 / scale);
        // (Not clipped to the frame: the size is the one that fits the label on a line, a word wider than the frame is broken by the layout, and a line has no
        // inside, its label standing beside it. `a_label_wider_than_its_frame_stays_in_it` pins that nothing runs past.)
        self.paint_laid(&laid, to_paper, None, who);
    }
}

/// The label of the object the shape is, when it is one: the text of its `User.ODFObject` row, cut at [`MOST_LABEL_CHARS`] characters.
pub(crate) fn label_of(cx: &Cx<'_, '_>, sc: &ShapeCtx<'_>) -> Option<String> {
    let marker = CellAddr::in_row("User", None, RowKey::name(MARKER_ROW), "Value");
    let text = cx.text_at(&sc.sheet, &marker)?;
    Some(text.chars().take(MOST_LABEL_CHARS).collect())
}

/// The size of the label's letters in paper inches for a frame `bw` wide and `bh` high (inches on paper) and a label of `chars` characters, or `None` when
/// they would be too small to read, or when the frame is not a size that can be worked with. `bh` of 0 is a line, whose height limits nothing.
pub(crate) fn label_size(bw: f64, bh: f64, chars: usize) -> Option<f64> {
    // (A width below 0 gives a size below 0 and is no label by the last line; a height below 0 would read as a line, so it is refused here.)
    if chars == 0 || !bw.is_finite() || !bh.is_finite() || bh < 0.0 {
        return None;
    }
    let by_width = bw / (chars as f64 * LETTER_EMS);
    let by_height = if bh > 0.0 { bh * LABEL_SHARE_OF_HEIGHT } else { f64::INFINITY };
    let size = LABEL_MAX_SIZE.min(by_width).min(by_height);
    (size >= LABEL_MIN_SIZE).then_some(size)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/painting/picture/placeholder/tests.rs"]
mod tests;
