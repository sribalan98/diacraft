//! Metafile pictures: the display list of `diacraft-metafile` drawn through the [`Target`] seam, so that the window, the PNG, the SVG and
//! the PDF all get the same picture.
//!
//! The items are filled and stroked paths (solid colours and the gradients of EMF+), bitmaps (decoded once, when the picture is kept, however
//! many items draw them) and text. Text goes through the font database: the family is found ignoring case, the letters are placed where the
//! file says (by the advances it gives, or the face's when it gives none), sized from the em or the cell, and written as outlines.
//! What the crate left out (`Picture::report`) and what is left out here (a symbol font that cannot be found, a bitmap that does not decode,
//! the frame's time running out) become one row for the picture, naming the first detail of the list.

mod decode_room;
mod meta_picture;
mod meta_text;

pub(crate) use decode_room::DecodeRoom;
pub(crate) use meta_picture::{MAX_DECODING_FRAMES, MetaPicture};

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_fonts::{Cover, Face};
use diacraft_metafile as mf;
use kurbo::{Affine, BezPath, Point, Rect, Stroke};
use vello_cpu::Pixmap;

use crate::frames::frame::{Frame, ShapeCtx};
use crate::frames::limits::{
    MAX_DASHES, MAX_GRADIENT_STOPS, MAX_METAFILE_ITEMS_PER_FRAME, MAX_STROKE_PX, MIN_DASH_PERIOD_PX, WORK_PER_DASH, WORK_PER_META_ITEM,
};
use crate::frames::skips::SkipKind;
use crate::painting::target::{Gradient, GradientKind, GradientStop, Paint, Refused, Target};

/// The most glyphs one metafile picture draws in a frame. A text run is at most 65,536 characters (the crate's cap), and each glyph is a
/// path to build and fill.
const MAX_GLYPHS_PER_PICTURE: usize = 100_000;
/// The slant of a made-up italic, as a share of the height.
const SLANT: f64 = 0.2;
/// The weight of a made-up bold, as a share of the em.
const EMBOLDEN: f64 = 0.035;
/// Items between two looks at the clock.
const ITEMS_PER_TIME_CHECK: usize = 64;
/// The most path elements of clips one metafile picture pushes in a draw. A clip of 100,000 points entered again and again by items that
/// alternate between two clips is a rasterisation of it each time; past this many elements the items under a clip are not drawn.
const MAX_CLIP_PUSH_ELEMENTS: usize = 4_000_000;

/// A bitmap decoded for drawing: premultiplied, perhaps reduced, and the size it had.
struct Bitmap {
    pixmap: Arc<Pixmap>,
    /// The size of the image in its own pixels, which source rectangles count in.
    size: (f64, f64),
}

/// Why a bitmap is not drawn.
enum NotDrawn {
    /// The bytes are not an image this renderer decodes.
    Undecodable(String),
    /// A cap held it back: the pixels a picture decodes, or the frame's time. It was not decoded.
    Cap(String),
}

/// The clips pushed on the target for the item being drawn, and which clip of the picture they are.
#[derive(Default)]
struct ClipState {
    current: u32,
    pushed: usize,
    /// The current clip lets nothing in the view through.
    hidden: bool,
}

/// What drawing a picture met that its report does not hold.
struct Drawing {
    report: mf::Report,
    glyphs: usize,
    out_of_range: usize,
    /// Path elements of clips pushed on the target so far: a clip is a path to rasterise each time it is entered (`MAX_CLIP_PUSH_ELEMENTS`).
    clip_elements: usize,
    /// The converted stops of the gradients met, by the address of the list.
    stops: HashMap<usize, Vec<GradientStop>>,
}

/// What placing and painting the glyphs of a metafile text needs.
struct TextInk<'a> {
    t: &'a mf::TextItem,
    face: &'a Face,
    to_paper: Affine,
    ascent: f64,
    descent: f64,
    em: f64,
    right: [f64; 2],
    up: [f64; 2],
    first: [f64; 2],
    end: [f64; 2],
    color: Rgba,
    glyphs: &'a [Option<(Face, u32)>],
    origins: &'a [[f64; 2]],
    chars: &'a [char],
    synthetic_bold: bool,
}

impl<T: Target> Frame<'_, '_, '_, T> {
    /// Draws a metafile into the box of a picture shape (the caller has cut to the frame or the clipping path: `clip`). The picture's frame
    /// (device pixels, y down, origin at its top-left corner) is stretched onto the box, top edge to top edge, each axis on its own,
    /// and the picture adds the clips of its own items. A clip is pushed once for the run of items that share it, and the frame's
    /// time budget is checked between small groups of items.
    pub(crate) fn draw_metafile(&mut self, sc: &ShapeCtx<'_>, meta: &MetaPicture, box_local: Rect, clip: &BezPath, who: &dyn Fn() -> String) {
        let pic = &meta.pic;
        let (pw, ph) = (pic.width, pic.height);
        if !(pw.is_finite() && ph.is_finite() && pw > 0.0 && ph > 0.0 && box_local.width() > 0.0 && box_local.height() > 0.0) {
            return;
        }
        // The frame's top edge on the box's top, each axis on its own: the frame is y down and the box y up.
        let to_paper = sc.to_paper * Affine::new([box_local.width() / pw, 0.0, 0.0, -box_local.height() / ph, box_local.x0, box_local.y1]);
        if !to_paper.as_coeffs().iter().all(|c| c.is_finite()) {
            return;
        }
        let mut drawing = Drawing { report: pic.report.clone(), glyphs: 0, out_of_range: 0, clip_elements: 0, stops: HashMap::new() };
        let mark = self.canvas.mark();
        self.canvas.push_clip(clip);
        let mut state = ClipState::default();
        for (n, item) in pic.items.iter().enumerate() {
            if self.meta_items >= MAX_METAFILE_ITEMS_PER_FRAME {
                drawing
                    .report
                    .note(mf::Detail::CapReached, || format!("more than {MAX_METAFILE_ITEMS_PER_FRAME} items of metafile pictures in a frame"));
                break;
            }
            self.meta_items += 1;
            // An item is work, counted before it is drawn.
            if !self.charge(WORK_PER_META_ITEM, who) {
                drawing.report.note(mf::Detail::CapReached, || "the frame's work ran out while the picture was drawn".to_owned());
                break;
            }
            // The clock is looked at every few items, and at every bitmap: one can cover the whole view.
            if (n % ITEMS_PER_TIME_CHECK == 0 || matches!(item.drawn, mf::Drawn::Bitmap(_))) && self.over_budget() {
                drawing.report.note(mf::Detail::CapReached, || "the frame's time ran out while the picture was drawn".to_owned());
                break;
            }
            if !self.enter_clip(&mut state, pic, item.clip, to_paper, &mut drawing) {
                continue;
            }
            match &item.drawn {
                mf::Drawn::Path(p) => self.meta_path(p, to_paper, &mut drawing, who),
                mf::Drawn::Bitmap(b) => self.meta_bitmap(b, meta, to_paper, &mut drawing, who),
                mf::Drawn::Text(t) => self.meta_text(t, to_paper, &mut drawing, who),
            }
        }
        // Closes the item clips and the cut to the frame.
        self.canvas.rewind(mark);
        self.note_metafile(&drawing, who);
    }

    /// Makes the clips on the target those of `index`. False when the item cannot show through them.
    fn enter_clip(&mut self, state: &mut ClipState, pic: &mf::Picture, index: u32, to_paper: Affine, drawing: &mut Drawing) -> bool {
        if state.current == index {
            return !state.hidden;
        }
        while state.pushed > 0 {
            self.canvas.pop_clip();
            state.pushed -= 1;
        }
        state.current = index;
        state.hidden = false;
        let Some(clip) = usize::try_from(index).ok().and_then(|i| pic.clips.get(i)) else { return true };
        for part in &clip.parts {
            if part.path.is_empty() {
                state.hidden = true;
                break;
            }
            let paper = to_paper * bez_of(&part.path);
            drawing.clip_elements = drawing.clip_elements.saturating_add(part.path.segs.len());
            if drawing.clip_elements > MAX_CLIP_PUSH_ELEMENTS {
                drawing.report.note(mf::Detail::CapReached, || "the clips of a metafile picture are entered too many times".to_owned());
                state.hidden = true;
                break;
            }
            // A clip that reaches past what the target takes (the frame with a hole, which excludes) is cut to a rectangle round the view; a
            // fill by the odd-crossings rule is the same inside it.
            match self.canvas.bring_in(paper, false, 0.0) {
                Ok(Some((cut, _))) => {
                    self.canvas.push_clip(&cut);
                    state.pushed += 1;
                }
                // The clip lies wholly outside the view: nothing of the item shows.
                Ok(None) => {
                    state.hidden = true;
                    break;
                }
                // A clip too far out to hand over is left off, and the frame says so.
                Err(Refused::OutOfRange) => drawing.out_of_range += 1,
            }
        }
        !state.hidden
    }

    fn meta_path(&mut self, p: &mf::PathItem, to_paper: Affine, drawing: &mut Drawing, who: &dyn Fn() -> String) {
        let paper = to_paper * bez_of(&p.path);
        if paper.is_empty() {
            return;
        }
        if let Some(fill) = &p.fill {
            let (paint, transform) = paint_of(&fill.paint, to_paper, &mut drawing.stops);
            match self.canvas.bring_in(paper.clone(), false, 0.0) {
                Ok(Some((path, _))) => match transform {
                    Some(t) => self.canvas.fill_with_paint_transform(&path, &paint, fill.even_odd, t),
                    None => self.canvas.fill(&path, &paint, fill.even_odd),
                },
                Ok(None) => {}
                Err(Refused::OutOfRange) => drawing.out_of_range += 1,
            }
        }
        if let Some(stroke) = &p.stroke {
            self.meta_stroke(stroke, &p.path, paper, to_paper, drawing, who);
        }
    }

    fn meta_stroke(
        &mut self,
        s: &mf::Stroke,
        frame_path: &mf::Path,
        paper: BezPath,
        to_paper: Affine,
        drawing: &mut Drawing,
        who: &dyn Fn() -> String,
    ) {
        let scale = to_paper.determinant().abs().sqrt();
        let ppi = self.px_per_inch.max(1.0e-9);
        let width = (s.width * scale).clamp(0.0, MAX_STROKE_PX / ppi);
        if !(width.is_finite() && width > 0.0) {
            return;
        }
        let cap = match s.cap {
            mf::Cap::Butt => kurbo::Cap::Butt,
            mf::Cap::Round => kurbo::Cap::Round,
            mf::Cap::Square => kurbo::Cap::Square,
        };
        let join = match s.join {
            mf::Join::Miter => kurbo::Join::Miter,
            mf::Join::Round => kurbo::Join::Round,
            mf::Join::Bevel => kurbo::Join::Bevel,
        };
        // A pen under a device pixel wide is drawn one wide; the dashes keep the lengths the pen gave them.
        let drawn = width.max(self.hairline());
        let mut stroke = Stroke::new(drawn).with_caps(cap).with_join(join).with_miter_limit(s.miter_limit.clamp(1.0, 100.0));
        if !s.dashes.is_empty() {
            // The dashes are dropped when they would make too many, or are too fine to see (as a shape's line is: `dash.rs`).
            let dashes: Vec<f64> = s.dashes.iter().map(|d| (d * scale).max(width * 1.0e-3)).collect();
            let period: f64 = dashes.iter().sum();
            let count = polygon_length(frame_path) * scale / period.max(f64::MIN_POSITIVE) * dashes.len() as f64;
            if period.is_finite() && period * ppi >= MIN_DASH_PERIOD_PX && count.is_finite() && count <= MAX_DASHES {
                // The dashes are work, counted before the stroke makes them; at most `MAX_DASHES`, so the cast keeps the count.
                if !self.charge((count.max(0.0).ceil() as u64).saturating_mul(WORK_PER_DASH), who) {
                    return;
                }
                stroke = stroke.with_dashes(s.dash_offset * scale, dashes);
            }
        }
        let paint = match &s.paint {
            mf::Paint::Linear(_) => paint_of(&s.paint, to_paper, &mut drawing.stops).0,
            other => Paint::Solid(flat_of(other)),
        };
        match self.canvas.bring_in(paper, true, drawn * ppi / 2.0 + 1.0) {
            Ok(Some((path, _))) => self.canvas.stroke(&path, &stroke, &paint),
            Ok(None) => {}
            Err(Refused::OutOfRange) => drawing.out_of_range += 1,
        }
    }

    fn meta_bitmap(&mut self, b: &mf::BitmapItem, meta: &MetaPicture, to_paper: Affine, drawing: &mut Drawing, who: &dyn Fn() -> String) {
        let Some(found) = meta.bitmaps.get(&key_of(&b.image)) else {
            // Not decoded yet: a later frame has it.
            drawing.report.note(mf::Detail::CapReached, || "a bitmap that is decoded over the next frames".to_owned());
            return;
        };
        let bitmap = match found {
            Ok(bitmap) => bitmap,
            Err(NotDrawn::Undecodable(why)) => {
                drawing.report.note(mf::Detail::BitmapUndecodable, || why.clone());
                return;
            }
            Err(NotDrawn::Cap(why)) => {
                drawing.report.note(mf::Detail::CapReached, || why.clone());
                return;
            }
        };
        let (iw, ih) = bitmap.size;
        // The source rectangle in the image's own pixels (all of it when the item names none), onto the parallelogram of three corners.
        let [sx, sy, sw, sh] = b.src.filter(|s| s[2] > 0.0 && s[3] > 0.0 && s.iter().all(|v| v.is_finite())).unwrap_or([0.0, 0.0, iw, ih]);
        let [ul, ur, ll] = b.quad;
        let (a, bb) = ((ur[0] - ul[0]) / sw, (ur[1] - ul[1]) / sw);
        let (c, d) = ((ll[0] - ul[0]) / sh, (ll[1] - ul[1]) / sh);
        let to_frame = Affine::new([a, bb, c, d, ul[0] - (sx * a + sy * c), ul[1] - (sx * bb + sy * d)]);
        // The pixmap may be the image reduced by a whole factor: its pixel space is scaled up to the image's.
        let (kx, ky) = (iw / f64::from(bitmap.pixmap.width()).max(1.0), ih / f64::from(bitmap.pixmap.height()).max(1.0));
        let place = to_paper * to_frame * Affine::scale_non_uniform(kx, ky);
        // Nothing outside the parallelogram of the draw is shown: the image has more than the source rectangle.
        let lr = [ur[0] + ll[0] - ul[0], ur[1] + ll[1] - ul[1]];
        let mut quad = BezPath::new();
        for (i, p) in [ul, ur, lr, ll].iter().enumerate() {
            let q = to_paper * Point::new(p[0], p[1]);
            if i == 0 { quad.move_to(q) } else { quad.line_to(q) }
        }
        quad.close_path();
        if !place.as_coeffs().iter().all(|v| v.is_finite()) {
            return;
        }
        match self.canvas.check(&quad, 0.0) {
            Ok(true) => {
                // Drawing the bitmap is work, by the pixels it covers.
                if !self.charge(self.image_work(f64::from(bitmap.pixmap.width()), f64::from(bitmap.pixmap.height()), place), who) {
                    return;
                }
                self.canvas.push_clip(&quad);
                self.canvas.image(&bitmap.pixmap, place);
                self.canvas.pop_clip();
            }
            Ok(false) => {}
            Err(Refused::OutOfRange) => drawing.out_of_range += 1,
        }
    }

    /// A face for `c` in the family's face, or in another that draws it, and the glyph. A face draws a character it has as a picture only if
    /// the picture's outline has ink ([`Face::draws`]), the test the search for a fallback makes of every face.
    fn meta_glyph(&self, face: &Face, c: char, symbol: bool, found: &mut HashMap<char, Option<(Face, u32)>>) -> Option<(Face, u32)> {
        if let Some(known) = found.get(&c) {
            return known.clone();
        }
        let answer = if face.draws(c) {
            Some((face.clone(), face.glyph_for(c)))
        } else if symbol && (c as u32) < 0x100 && face.draws(char::from_u32(0xF000 + c as u32).unwrap_or(c)) {
            // A symbol font maps its codes into the private area.
            let shifted = char::from_u32(0xF000 + c as u32).unwrap_or(c);
            Some((face.clone(), face.glyph_for(shifted)))
        } else {
            match self.fonts.covering_checked(&[c]) {
                Cover::Found(other) => {
                    let gid = other.glyph_for(c);
                    Some((other, gid))
                }
                Cover::Missing | Cover::Cut => None,
            }
        };
        found.insert(c, answer.clone());
        answer
    }

    fn meta_text(&mut self, t: &mf::TextItem, to_paper: Affine, drawing: &mut Drawing, who: &dyn Fn() -> String) {
        let started = self.clock.now();
        let Some((face, synthetic_italic, synthetic_bold, chars)) = self.text_room(t, drawing, who) else { return };
        // A clear text paints nothing, so no glyph of it is looked for. It is counted as other text is.
        let color = rgba(t.color);
        if color.a == 0 {
            return;
        }
        let (ascent, descent) = (face.ascent_share(), face.descent_share());
        // The size is an em, or the cell of a line: the cell is the face's ascent and descent together.
        let em = if t.cell && ascent + descent > 0.0 { t.size / (ascent + descent) } else { t.size };
        let slant = if synthetic_italic { SLANT } else { 0.0 };
        let right = [t.basis[0] * em, t.basis[1] * em];
        let up = [t.basis[2] * em + right[0] * slant, t.basis[3] * em + right[1] * slant];
        let glyphs = self.glyphs_of(&face, t.font.symbol, &chars, started, drawing);
        // The advance of each character in ems, from the glyph's own face.
        let advance = |g: &Option<(Face, u32)>| g.as_ref().map_or(0.5, |(f, gid)| f.advance(*gid) / f.units_per_em().max(1.0));
        let shares: Vec<f64> = glyphs.iter().map(advance).collect();
        let mut origins = meta_text::origins_of(&t.placement, right, &shares);
        // Where the reference point sits against the line: the baseline is an ascent below the top, or a descent above the bottom.
        let lift = match t.v_align {
            mf::VAlign::Top => -ascent,
            mf::VAlign::Baseline => 0.0,
            mf::VAlign::Bottom => descent,
        };
        if lift != 0.0 {
            for o in &mut origins {
                o[0] += up[0] * lift;
                o[1] += up[1] * lift;
            }
        }
        if origins.is_empty() {
            return;
        }
        let (first, last) = (origins.first().copied().unwrap_or([0.0; 2]), origins.last().copied().unwrap_or([0.0; 2]));
        let end = [last[0] + right[0] * shares.last().copied().unwrap_or(0.0), last[1] + right[1] * shares.last().copied().unwrap_or(0.0)];
        let ink = TextInk {
            t,
            face: &face,
            to_paper,
            ascent,
            descent,
            em,
            right,
            up,
            first,
            end,
            color,
            glyphs: &glyphs,
            origins: &origins,
            chars: &chars,
            synthetic_bold,
        };
        self.paint_glyphs(&ink, drawing);
        self.paint_rules(&ink, drawing);
        self.text_time += self.clock.since(started);
    }

    fn meta_fill(&mut self, path: &BezPath, color: Rgba, drawing: &mut Drawing) {
        match self.canvas.bring_in(path.clone(), false, 0.0) {
            Ok(Some((p, _))) => self.canvas.fill(&p, &Paint::Solid(color), false),
            Ok(None) => {}
            Err(Refused::OutOfRange) => drawing.out_of_range += 1,
        }
    }

    fn meta_outline(&mut self, path: &BezPath, width: f64, color: Rgba, drawing: &mut Drawing) {
        let stroke = Stroke::new(width).with_join(kurbo::Join::Round).with_caps(kurbo::Cap::Round);
        match self.canvas.check(path, width * self.px_per_inch) {
            Ok(true) => self.canvas.stroke(path, &stroke, &Paint::Solid(color)),
            Ok(false) => {}
            Err(Refused::OutOfRange) => drawing.out_of_range += 1,
        }
    }

    /// One row for the picture, naming the first detail that applies, and the others in its words.
    fn note_metafile(&self, drawing: &Drawing, who: &dyn Fn() -> String) {
        if drawing.out_of_range > 0 {
            self.cx
                .note(SkipKind::OutOfRange, || format!("{}: {} parts of an EMF or WMF picture too far from the page", who(), drawing.out_of_range));
        }
        let Some(first) = drawing.report.first() else { return };
        let kind = match first {
            mf::Detail::GdiFallback => SkipKind::MetafileGdiFallback,
            mf::Detail::EmfPlusMisplaced => SkipKind::MetafileEmfPlusMisplaced,
            mf::Detail::RecordSkipped => SkipKind::MetafileRecordSkipped,
            mf::Detail::GlyphIndexText => SkipKind::MetafileGlyphIndexText,
            mf::Detail::FontMissing => SkipKind::MetafileFontMissing,
            mf::Detail::BitmapUndecodable => SkipKind::MetafileBitmapUndecodable,
            mf::Detail::CutShort => SkipKind::MetafileCutShort,
            mf::Detail::CapReached => SkipKind::MetafileCapReached,
        };
        self.cx.note(kind, || {
            let all: Vec<String> = drawing.report.entries().iter().map(|(d, n, why)| format!("{} ({n}): {why}", d.name())).collect();
            format!("{}: {}", who(), all.join("; "))
        });
    }
}

fn key_of(image: &mf::Image) -> usize {
    match image {
        mf::Image::Rgba { data, .. } => Arc::as_ptr(data) as usize,
        mf::Image::Encoded(data) => Arc::as_ptr(data) as usize,
    }
}

fn rgba(c: [u8; 4]) -> Rgba {
    Rgba { r: c[0], g: c[1], b: c[2], a: c[3] }
}

/// A path of a metafile's display list as a curve path, its points as they are.
pub fn bez_of(p: &mf::Path) -> BezPath {
    let pt = |q: mf::Pt| Point::new(f64::from(q[0]), f64::from(q[1]));
    let mut out = BezPath::with_capacity(p.segs.len());
    for s in &p.segs {
        match *s {
            mf::Seg::Move(a) => out.move_to(pt(a)),
            mf::Seg::Line(a) => out.line_to(pt(a)),
            mf::Seg::Cubic(a, b, c) => out.curve_to(pt(a), pt(b), pt(c)),
            mf::Seg::Close => out.close_path(),
        }
    }
    out
}

/// The length of a path's control polygon, in the path's units: an upper bound on its length, for the count of dashes.
fn polygon_length(p: &mf::Path) -> f64 {
    let mut total = 0.0;
    let mut last: Option<mf::Pt> = None;
    let dist = |a: mf::Pt, b: mf::Pt| (f64::from(b[0]) - f64::from(a[0])).hypot(f64::from(b[1]) - f64::from(a[1]));
    for s in &p.segs {
        match *s {
            mf::Seg::Move(a) => last = Some(a),
            mf::Seg::Line(a) => {
                if let Some(l) = last {
                    total += dist(l, a);
                }
                last = Some(a);
            }
            mf::Seg::Cubic(a, b, c) => {
                if let Some(l) = last {
                    total += dist(l, a) + dist(a, b) + dist(b, c);
                }
                last = Some(c);
            }
            mf::Seg::Close => {}
        }
    }
    total
}

/// The stops of a gradient for a target: in order, in 0 to 1, and no more than `MAX_GRADIENT_STOPS`... times four, since a file's
/// gradients (EMF+ blend patterns) hold more than a shape's.
fn stops_of(stops: &[(f64, [u8; 4])]) -> Vec<GradientStop> {
    let mut sorted: Vec<GradientStop> = stops.iter().map(|(o, c)| GradientStop { offset: o.clamp(0.0, 1.0), color: rgba(*c) }).collect();
    sorted.sort_by(|a, b| a.offset.total_cmp(&b.offset));
    let most = MAX_GRADIENT_STOPS * 4;
    if sorted.len() > most {
        let step = sorted.len().div_ceil(most);
        // The last stop's colour is painted from its place to the end of the gradient, so it is kept when the step passes it.
        let last = sorted.last().filter(|_| !(sorted.len() - 1).is_multiple_of(step)).copied();
        sorted = sorted.into_iter().step_by(step).collect();
        if let Some(last) = last {
            sorted.truncate(most - 1);
            sorted.push(last);
        }
    }
    sorted
}

/// The stops of a gradient, converted once for the picture: items filled by one brush share the list (an `Arc`), and converting it (a sort of
/// up to 4,096 stops) for each of 400,000 items would cost more than drawing them.
fn stops_cached(cache: &mut HashMap<usize, Vec<GradientStop>>, stops: &Arc<[(f64, [u8; 4])]>) -> Vec<GradientStop> {
    let key = Arc::as_ptr(stops) as *const u8 as usize;
    cache.entry(key).or_insert_with(|| stops_of(stops)).clone()
}

/// A paint, and the transform to give with it (for a gradient whose own space is not paper).
fn paint_of(p: &mf::Paint, to_paper: Affine, cache: &mut HashMap<usize, Vec<GradientStop>>) -> (Paint, Option<Affine>) {
    match p {
        mf::Paint::Solid(c) => (Paint::Solid(rgba(*c)), None),
        mf::Paint::Linear(l) => {
            let (a, b) = (to_paper * Point::new(l.start[0], l.start[1]), to_paper * Point::new(l.end[0], l.end[1]));
            (Paint::Gradient(Gradient { kind: GradientKind::Linear { start: a, end: b }, stops: stops_cached(cache, &l.stops) }), None)
        }
        mf::Paint::Radial(r) => {
            let own = Affine::new([r.basis[0], r.basis[1], r.basis[2], r.basis[3], r.center[0], r.center[1]]);
            (
                Paint::Gradient(Gradient { kind: GradientKind::Radial { center: Point::ORIGIN, radius: 1.0 }, stops: stops_cached(cache, &r.stops) }),
                Some(to_paper * own),
            )
        }
    }
}

/// The colour that stands for a paint where only a colour can be used (a stroke by a radial gradient): its first stop.
fn flat_of(p: &mf::Paint) -> Rgba {
    match p {
        mf::Paint::Solid(c) => rgba(*c),
        mf::Paint::Linear(l) => l.stops.first().map_or(Rgba::BLACK, |s| rgba(s.1)),
        mf::Paint::Radial(r) => r.stops.first().map_or(Rgba::BLACK, |s| rgba(s.1)),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/painting/picture/metafile/tests.rs"]
mod tests;
