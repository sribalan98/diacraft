//! The EMF+ half of a Dual file as the walk goes (section I): which records come before which, so that each kind of player draws every item once, in the reference app's own form.
//!
//! **Items.** An item drawn by EMF+ writes its EMF+ records in a comment just before its GDI records ([`EmfTarget::plus_item`]): a player of EMF+ draws the
//! comment and passes over the GDI records, a player of GDI the other way round. An item drawn by GDI only, text among them, goes in a **GetDC section**
//! ([`EmfTarget::gdi_only`]), which both draw; it resets the clip and sets the prologue and clips again, since a player of EMF+ passed over them.
//! **Frames**: each item, a GetDC section included, is in a frame that its comment opens with `Save` and the next comment closes.
//! **Clips**: an EMF+ `Save` and `SetClipPath` before the GDI clip, and a `Restore` before the GDI restore. A clip whose path passes an object's
//! points is held by the GDI records only, and every item under it is then drawn by GDI only. A Dual file holds at most [`MAX_DUAL_CLIPS`] clips in force and
//! [`MAX_DUAL_CLIP_POINTS`] of their points; the start intersects the clip with the picture's frame, and the end resets it.

mod plus_line;
mod unions;

pub(crate) use plus_line::PlusLine;
pub(crate) use unions::Unions;

use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_render::Paint;
use kurbo::{Affine, BezPath, Cap, Join, Stroke};

use crate::Refusal;
use crate::limits::{MAX_CLIPS, MAX_DASH_LENGTHS, MAX_DUAL_CLIP_POINTS, MAX_DUAL_CLIPS, MAX_PATH_OBJECT_POINTS, MAX_TWIPS, TWIPS_PER_PIXEL};
use crate::path::{self, Plan, in_twips};
use crate::plus::{self, Comment, IDENTITY, Item, Objects, Pen, Unit, id};
use crate::records::ty;
use crate::target::{Dashing, EmfTarget, OUTLINE_POINTS_PER_DASH, each_dash, figures, ordered_dashes, visible_dots};

/// A clip pushed and not popped, as a GetDC section lays it again and as the EMF+ records hold it.
enum Laid {
    /// A clip that leaves nothing, or one refused: nothing is drawn under it.
    Nothing,
    /// A clip in the file: its path in twips and its plan, and whether the EMF+ records hold it (`Save` and `SetClipPath`).
    Clip { path: Arc<BezPath>, plan: Plan, plus: bool },
}

/// The EMF+ half's own state.
#[derive(Default)]
pub(crate) struct Dual {
    comment: Comment,
    objects: Objects,
    /// In step with the target's clips.
    laid: Vec<Laid>,
    /// The EMF+ saves of clips in force: a clip's stack index is its depth, and an item's one more.
    saves: u32,
    /// The clips in force that the EMF+ records do not hold.
    blind: usize,
    /// The stack index of the item whose frame is open, closed by the next comment.
    open: Option<u32>,
}

/// How a fill is drawn in the EMF+ half.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum PlusFill {
    /// No EMF+ records: the file is not Dual, or the fill draws nothing.
    Off,
    /// An EMF+ fill: its path in twips (the fill's own, or the union that makes it the same under both fill rules, `as_is` false), its
    /// colour.
    Fill { twips: BezPath, argb: u32, as_is: bool },
    /// Drawn by GDI only, in a GetDC section.
    GdiOnly,
}

impl Dual {
    /// The comment's first records: the close of the item open, if one is.
    fn close_open(&mut self, out: &mut crate::records::Out) -> bool {
        match self.open.take() {
            Some(k) => Item { out, comment: &mut self.comment, objects: &mut self.objects }.close(k),
            None => out.ok(),
        }
    }
}

impl EmfTarget {
    /// Whether the file is EMF+ Dual.
    pub(crate) fn is_dual(&self) -> bool {
        self.dual.is_some()
    }

    /// Whether every item must be drawn by GDI only: a clip in force is one the EMF+ records do not hold.
    pub(crate) fn plus_blind(&self) -> bool {
        self.dual.as_ref().is_some_and(|d| d.blind > 0)
    }

    /// The start of a Dual file after the EMF header: the EMF+ header at `dpi`, the prologue, the settings comment that ends in
    /// `GetDC`, and the first GetDC section, which only resets the clip.
    pub(crate) fn plus_start(&mut self, dpi: u32) {
        plus::header(&mut self.out, dpi);
        self.prologue();
        let k = f64::from(TWIPS_PER_PIXEL);
        let (w, h) = self.twips();
        plus::settings(&mut self.out, (f64::from(w) / k) as f32, (f64::from(h) / k) as f32);
        self.out.simple(ty::SAVEDC, &[]);
        // RGN_COPY (5) with no region: the clip back to the default (MS-EMF §2.3.2.2).
        self.out.simple(ty::EXTSELECTCLIPRGN, &[0, 5]);
        if let Some(mut r) = self.out.rec(ty::RESTOREDC, 4) {
            r.i32(-1);
        }
    }

    /// The item hook: closes any GetDC section, then writes one comment (or more) before the item's GDI records:
    /// the close of the item open, the opening of this item's frame in `unit`, and the records `write` gives. Answers false when the file is
    /// refused. In a file that is not Dual nothing is written and the answer is true.
    pub(crate) fn plus_item(&mut self, unit: Unit, write: impl FnOnce(&mut Item<'_>) -> bool) -> bool {
        if self.dual.is_none() {
            return true;
        }
        self.close_section();
        let Some(d) = self.dual.as_mut() else {
            return true;
        };
        let k = d.saves.saturating_add(1);
        let ok = d.close_open(&mut self.out) && {
            let mut item = Item { out: &mut self.out, comment: &mut d.comment, objects: &mut d.objects };
            item.open(k, &unit.matrix()) && write(&mut item)
        };
        d.open = Some(k);
        d.comment.flush(&mut self.out) && ok
    }

    /// A comment of a clip or of the end: the close of the item open, then `write`'s records, with no frame of its own.
    fn plus_frameless(&mut self, write: impl FnOnce(&mut Item<'_>) -> bool) -> bool {
        self.close_section();
        let Some(d) = self.dual.as_mut() else {
            return true;
        };
        let ok = d.close_open(&mut self.out) && write(&mut Item { out: &mut self.out, comment: &mut d.comment, objects: &mut d.objects });
        d.comment.flush(&mut self.out) && ok
    }

    /// Before the GDI records of an item that has no EMF+ records: in a Dual file, a GetDC section is opened if none is.
    pub(crate) fn gdi_only(&mut self) {
        if self.dual.is_some() && !self.out.section {
            self.open_section();
        }
    }

    /// Opens a GetDC section: the clean-up; a comment that closes the item open and opens this one's frame in the identity, then
    /// `GetDC`; a save, the clip reset, the prologue again and the clips in force again, outermost first. The fill rule, the text colour and
    /// the mitre limit are then unknown.
    fn open_section(&mut self) {
        if !self.out.ok() {
            return;
        }
        self.clean_up();
        let Some(d) = self.dual.as_mut() else {
            return;
        };
        let k = d.saves.saturating_add(1);
        let _written = d.close_open(&mut self.out) && {
            let mut item = Item { out: &mut self.out, comment: &mut d.comment, objects: &mut d.objects };
            item.open(k, &IDENTITY) && item.get_dc()
        };
        d.open = Some(k);
        d.comment.flush(&mut self.out);
        self.out.section = true;
        if !self.save() {
            // Refused: no save to close.
            self.out.section = false;
            return;
        }
        // The clip back to the default inside the save, so that a player of GDI holds the clips laid again once.
        self.out.simple(ty::EXTSELECTCLIPRGN, &[0, 5]);
        self.prologue();
        self.forget_state();
        let clips: Vec<(Arc<BezPath>, Plan)> = match &self.dual {
            Some(d) => d
                .laid
                .iter()
                .filter_map(|l| match l {
                    Laid::Clip { path, plan, .. } => Some((Arc::clone(path), *plan)),
                    Laid::Nothing => None,
                })
                .collect(),
            None => Vec::new(),
        };
        for (path, plan) in clips {
            if !self.clip_to(&path, Affine::IDENTITY, &plan, true) {
                return;
            }
        }
    }

    /// Closes the GetDC section open, if one is: the clean-up and its restore. Its frame stays open until the next comment.
    pub(crate) fn close_section(&mut self) {
        if self.out.section {
            self.restore();
            self.out.section = false;
        }
    }

    /// The EMF+ half of `push_clip`: before the GDI save and clip, in a Dual file, the item open closed, then `Save`, the clip's
    /// path (`twips`, as the GDI records write it, in pixels) in id 2 and `SetClipPath`, or nothing when the path passes an object's points.
    /// False when a cap on a Dual file refuses it. Answers true and writes nothing in a file that is not Dual.
    pub(crate) fn plus_push_clip(&mut self, twips: &Arc<BezPath>, plan: &Plan) -> bool {
        let Some(d) = self.dual.as_ref() else {
            return true;
        };
        let in_force = d.laid.iter().filter(|l| matches!(l, Laid::Clip { .. })).count();
        let clip_points: u64 = d.laid.iter().map(|l| if let Laid::Clip { plan, .. } = l { plan.points } else { 0 }).sum();
        let k = d.saves.saturating_add(1);
        if in_force >= MAX_DUAL_CLIPS {
            self.out.refuse(Refusal::DualSaves);
            return false;
        }
        if clip_points.saturating_add(plan.points) > MAX_DUAL_CLIP_POINTS {
            self.out.refuse(Refusal::DualClipPoints);
            return false;
        }
        // The clip's GDI save goes outside any section, whether or not the EMF+ records hold it: a section is the innermost save.
        self.close_section();
        let floats = path::floats(twips.iter(), Affine::IDENTITY, Unit::Px).filter(|f| !f.is_empty() && f.fits());
        let held = floats.is_some();
        if let Some(f) = floats {
            // The SetClipPath counts toward the clips, and the reader keeps the clip as it does a GDI one.
            if !self.count_clip() {
                return false;
            }
            let ok = self.plus_frameless(|item| {
                if !item.save(k) {
                    return false;
                }
                let Some(n) = item.path(id::CLIP, &f) else {
                    return false;
                };
                item.set_clip_path(id::CLIP)
                    && item.out.charge_plus_reader(
                        clip_points.saturating_add(n).saturating_mul(2),
                        n.saturating_mul(2).saturating_add(clip_points).saturating_add(2),
                    )
            });
            if !ok {
                return false;
            }
        }
        // A clip the EMF+ records do not hold makes every item under it GDI only, in sections that lay it again.
        if let Some(d) = self.dual.as_mut() {
            if held {
                d.saves = d.saves.saturating_add(1);
            } else {
                d.blind = d.blind.saturating_add(1);
            }
            d.laid.push(Laid::Clip { path: Arc::clone(twips), plan: *plan, plus: held });
        }
        true
    }

    /// The EMF+ half of a clip that leaves nothing, or that was refused: nothing in the file, and nothing laid again.
    pub(crate) fn plus_push_nothing(&mut self) {
        if let Some(d) = self.dual.as_mut() {
            d.laid.push(Laid::Nothing);
        }
    }

    /// Takes back the EMF+ half of the clip just pushed, when its GDI save was refused: the file is refused, and the stacks stay in step.
    pub(crate) fn plus_unpush(&mut self) {
        if let Some(d) = self.dual.as_mut() {
            match d.laid.pop() {
                Some(Laid::Clip { plus: true, .. }) => d.saves = d.saves.saturating_sub(1),
                Some(Laid::Clip { plus: false, .. }) => d.blind = d.blind.saturating_sub(1),
                _ => {}
            }
        }
    }

    /// The EMF+ half of `pop_clip`: before the GDI restore, the section open closed, then a comment that closes the item open
    /// and restores the clip's save.
    pub(crate) fn plus_pop(&mut self) {
        let Some(d) = self.dual.as_mut() else {
            return;
        };
        let restore = match d.laid.pop() {
            Some(Laid::Clip { plus: true, .. }) => {
                let k = d.saves;
                d.saves = d.saves.saturating_sub(1);
                Some(k)
            }
            Some(Laid::Clip { plus: false, .. }) => {
                d.blind = d.blind.saturating_sub(1);
                None
            }
            _ => return,
        };
        match restore {
            Some(k) => {
                self.plus_frameless(|item| item.restore(k));
            }
            None => self.close_section(),
        }
    }

    /// The end of the EMF+ half, before the GDI clean-up and `EMR_EOF`: the section open is closed.
    pub(crate) fn plus_close(&mut self) {
        if self.dual.is_some() {
            self.close_section();
        }
    }

    /// The last comment, just before `EMR_EOF`, after the clean-up: the close of the item open, the clip reset to the
    /// infinite region, and `EmfPlusEndOfFile`.
    pub(crate) fn plus_end(&mut self) {
        if self.dual.is_some() {
            self.plus_frameless(|item| item.reset_clip() && item.end_of_file());
        }
    }

    /// Counts a clip path written (the 100,000 clips). False when it passes the cap.
    fn count_clip(&mut self) -> bool {
        if self.clips_written.saturating_add(2) > MAX_CLIPS {
            self.out.refuse(Refusal::Clips);
            return false;
        }
        self.clips_written += 1;
        true
    }
}

impl EmfTarget {
    /// The EMF+ form of a fill of `path` (taken to twips by `m`) in `c`: its own path when it fills by odd crossings or is a convex
    /// polygon, else the union of the path under the non-zero rule; drawn by GDI only when that union is refused or past its budget, when the
    /// path passes an object's points, or under a clip the EMF+ records do not hold. `Off` when it draws nothing in either half.
    pub(crate) fn plus_fill(&mut self, path: &BezPath, m: Affine, even_odd: bool, c: Rgba) -> PlusFill {
        if self.dual.is_none() {
            return PlusFill::Off;
        }
        if self.plus_blind() {
            return PlusFill::GdiOnly;
        }
        let argb = plus::argb(c);
        let as_is = even_odd || path::convex(path, m);
        let twips = if as_is {
            in_twips(path, m)
        } else {
            let twips = in_twips(path, m);
            match self.unions.unite(&twips) {
                Some(u) => u,
                None => return PlusFill::GdiOnly,
            }
        };
        match points_of(&twips) {
            Some(0) | None => PlusFill::Off,
            Some(n) if n <= MAX_PATH_OBJECT_POINTS => PlusFill::Fill { twips, argb, as_is },
            Some(_) => PlusFill::GdiOnly,
        }
    }

    /// The EMF+ form of a line of `path` (through the target's transform) by `stroke` in `paint`: its own path with a solid
    /// pen, or with the pen's own dashes; or, for the dashed lines leaves out, its dashes as figures. Drawn by GDI only when the paint
    /// is a gradient, when a path or a dash passes an object's points, or under a clip the EMF+ records do not hold. `Off` when the line draws
    /// nothing in either half.
    pub(crate) fn plus_line(&mut self, path: &BezPath, stroke: &Stroke, paint: &Paint, dashing: &Dashing) -> PlusLine {
        let Paint::Solid(c) = paint else {
            return PlusLine::GdiOnly;
        };
        if self.dual.is_none() {
            return PlusLine::Off;
        }
        if self.plus_blind() {
            return PlusLine::GdiOnly;
        }
        let width = stroke.width * self.scale;
        if !(width.is_finite() && width <= MAX_TWIPS) {
            return PlusLine::Off;
        }
        let mut pen = plus_pen(stroke);
        pen.argb = plus::argb(*c);
        let own = in_twips(path, self.to_px);
        let Some(points) = points_of(&own).filter(|&n| n > 0) else { return PlusLine::Off };
        let (pattern, offset) = match dashing {
            Dashing::Solid => {
                return if points <= MAX_PATH_OBJECT_POINTS { PlusLine::Line { paths: vec![own], pen, width, own: true } } else { PlusLine::GdiOnly };
            }
            Dashing::Dashed(pattern, offset) => (pattern, *offset),
        };
        let ready = visible_dots(pattern, stroke.start_cap);
        if plus::PEN_DASHES
            && points <= MAX_PATH_OBJECT_POINTS
            && let Some(cap) = dash_cap(stroke)
            && let Some(lengths) = pen_lengths(&ready, offset, width, stroke.start_cap)
        {
            pen.dashes = Some((cap, lengths));
            return PlusLine::Line { paths: vec![own], pen, width, own: true };
        }
        // The dashes as figures, laid out and ordered as the GDI half lays them, one at a time. Each is at least 4 points of the
        // GDI half's outline, which refuses the picture past the points left: counted first, so the words are that cap's.
        let Some(figures) = self.dash_figures(&own, &ready, offset) else { return PlusLine::Off };
        let (left, mut total) = (self.out.plus_points_left(), 0u64);
        for dash in crate::target::figures(figures.elements()) {
            let Some(n) = path::floats(dash.iter().copied(), Affine::IDENTITY, Unit::Px).map(|f| f.len()) else { continue };
            if n > MAX_PATH_OBJECT_POINTS {
                return PlusLine::GdiOnly;
            }
            total = total.saturating_add(n as u64);
            if total > left {
                self.out.refuse(Refusal::Points);
                return PlusLine::Off;
            }
        }
        let paths = split_objects(&figures, left);
        if paths.is_empty() {
            return PlusLine::Off;
        }
        PlusLine::Line { paths, pen, width, own: false }
    }

    /// The ordered dash figures of `own` by `pattern` from `offset`, or `None` when there are none or the GDI half's outline would pass its points.
    fn dash_figures(&mut self, own: &BezPath, pattern: &[f64], offset: f64) -> Option<BezPath> {
        let dashes = self.out.points_left() / OUTLINE_POINTS_PER_DASH;
        let (mut run, mut count, mut out) = (Vec::new(), 0u64, Vec::new());
        for figure in figures(own.elements()) {
            each_dash(figure, pattern, offset, &mut run, &mut |_| {
                count += 1;
                count <= dashes
            });
            if count > dashes {
                self.out.refuse(Refusal::Points);
                return None;
            }
            ordered_dashes(figure, pattern, offset, &mut run, &mut |d| {
                if path::floats(d.iter().copied(), Affine::IDENTITY, Unit::Px).is_some() {
                    out.extend_from_slice(d);
                }
                true
            });
        }
        (!out.is_empty()).then(|| BezPath::from_vec(out))
    }

    /// The EMF+ half of a fill before its GDI records: its comment, or a GetDC section for a fill drawn by GDI only.
    pub(crate) fn begin_fill(&mut self, f: &PlusFill) {
        match f {
            PlusFill::Off => {}
            PlusFill::GdiOnly => self.gdi_only(),
            PlusFill::Fill { twips, argb, .. } => {
                self.plus_item(Unit::Inch, |item| write_fill(item, twips, *argb, Unit::Inch).is_some());
            }
        }
    }

    /// The EMF+ half of a line before its GDI records.
    pub(crate) fn begin_line(&mut self, l: &PlusLine) {
        match l {
            PlusLine::Off => {}
            PlusLine::GdiOnly => self.gdi_only(),
            PlusLine::Line { paths, pen, width, .. } => {
                let unit = l.unit();
                self.plus_item(unit, |item| write_line(item, paths, pen, *width, unit));
            }
        }
    }

    /// The EMF+ half of a fill and its line on the same path, in one comment: the fill, then the line, drawing the fill's path
    /// again when it is the line's own; in EMUs when the line's pen is dashed. When either is not an EMF+ item they go apart, the fill
    /// first; answers whether they went together.
    pub(crate) fn begin_pair(&mut self, f: &PlusFill, l: &PlusLine) -> bool {
        match (f, l) {
            (PlusFill::Fill { twips, argb, .. }, PlusLine::Line { paths, pen, width, own }) => {
                let unit = l.unit();
                let same = *own && paths.len() == 1 && paths.first().is_some_and(|p| p.elements() == twips.elements());
                self.plus_item(unit, |item| {
                    let Some(n) = write_fill(item, twips, *argb, unit) else {
                        return false;
                    };
                    if same {
                        item.pen(&Pen { width: unit.of_twips(*width) as f32, ..pen.clone() }) && item.draw_path(id::PATH, n)
                    } else {
                        write_line(item, paths, pen, *width, unit)
                    }
                });
                true
            }
            _ => false,
        }
    }
}

/// The pen a line's stroke asks for, without its colour.
fn plus_pen(stroke: &Stroke) -> Pen {
    let join = match stroke.join {
        Join::Miter => plus::JOIN_MITER_CLIPPED,
        Join::Bevel => plus::JOIN_BEVEL,
        Join::Round => plus::JOIN_ROUND,
    };
    let miter = (stroke.join == Join::Miter).then(|| if stroke.miter_limit.is_finite() { stroke.miter_limit.clamp(1.0, 1.0e6) as f32 } else { 1.0 });
    Pen { width: 0.0, start_cap: plus_cap(stroke.start_cap), end_cap: plus_cap(stroke.end_cap), join, miter, dashes: None, argb: 0 }
}

/// The path objects of the dash figures of `figures`, each at most [`MAX_PATH_OBJECT_POINTS`] points and the whole within `left`.
fn split_objects(figures: &BezPath, left: u64) -> Vec<BezPath> {
    let (mut paths, mut cur, mut cur_points, mut total) = (Vec::new(), Vec::new(), 0usize, 0u64);
    for dash in crate::target::figures(figures.elements()) {
        let Some(n) = path::floats(dash.iter().copied(), Affine::IDENTITY, Unit::Px).map(|f| f.len()) else { continue };
        total = total.saturating_add(n as u64);
        if n > MAX_PATH_OBJECT_POINTS || total > left {
            return Vec::new();
        }
        if cur_points.saturating_add(n) > MAX_PATH_OBJECT_POINTS {
            paths.push(BezPath::from_vec(std::mem::take(&mut cur)));
            cur_points = 0;
        }
        cur.extend_from_slice(dash);
        cur_points = cur_points.saturating_add(n);
    }
    if cur_points > 0 {
        paths.push(BezPath::from_vec(cur));
    }
    paths
}

/// `DashedLineCapType` of a dashed pen: flat for butt caps, round for round ones; a square or mixed cap keeps figures.
fn dash_cap(stroke: &Stroke) -> Option<i32> {
    match (stroke.start_cap, stroke.end_cap) {
        (Cap::Butt, Cap::Butt) => Some(plus::DASH_CAP_FLAT),
        (Cap::Round, Cap::Round) => Some(plus::DASH_CAP_ROUND),
        _ => None,
    }
}

/// The lengths of a dashed pen in widths of the pen, from the pattern made ready (twips: an odd pattern written twice over, the
/// dots of round caps lengthened, as the GDI half's), the pen's width in twips and its caps, or `None` when the line keeps figures: an offset
/// that is not a whole number of the pattern's lengths, a width under 1 px (15 twips), an entry that is not above 0, more than
/// [`MAX_DASH_LENGTHS`] entries, or a length that is not a finite `f32`. Under round caps a player draws the round dash cap inside the entry,
/// where DiaCraft's canvas shows half a width beyond each end of the mark, so each mark gains a width and each gap loses one; a gap no longer
/// than the width keeps figures (as amended).
pub(crate) fn pen_lengths(ready: &[f64], offset: f64, width: f64, cap: Cap) -> Option<Vec<f32>> {
    if ready.is_empty() || ready.len() > MAX_DASH_LENGTHS || !(width.is_finite() && width >= f64::from(TWIPS_PER_PIXEL)) {
        return None;
    }
    let period: f64 = ready.iter().sum();
    if !(period.is_finite() && period > 0.0 && offset.is_finite()) {
        return None;
    }
    let turns = (offset / period).round();
    if (offset - turns * period).abs() > 1.0e-6 * period {
        return None;
    }
    let round = cap == Cap::Round;
    let mut out = Vec::with_capacity(ready.len());
    for (i, e) in ready.iter().enumerate() {
        let e = if round { if i % 2 == 0 { *e + width } else { *e - width } } else { *e };
        let l = (e / width) as f32;
        if !(e > 0.0 && l.is_finite() && l > 0.0) {
            return None;
        }
        out.push(l);
    }
    Some(out)
}

/// The EMF+ points a path in twips has: 0 for a path with no figure, `None` for one out of range.
fn points_of(twips: &BezPath) -> Option<usize> {
    path::floats(twips.iter(), Affine::IDENTITY, Unit::Px).map(|f| f.len())
}

/// The cap of an EMF+ pen (`LineCapType`).
fn plus_cap(cap: Cap) -> i32 {
    match cap {
        Cap::Butt => plus::CAP_FLAT,
        Cap::Square => plus::CAP_SQUARE,
        Cap::Round => plus::CAP_ROUND,
    }
}

/// A fill's path in id 0, in `unit`, and its `FillPath`; the path's points, or `None` when the file is refused.
fn write_fill(item: &mut Item<'_>, twips: &BezPath, argb: u32, unit: Unit) -> Option<u64> {
    let floats = path::floats(twips.iter(), Affine::IDENTITY, unit)?;
    let n = item.path(id::PATH, &floats)?;
    item.fill_path(id::PATH, argb, n).then_some(n)
}

/// A line's paths, each in id 0 in `unit` and drawn by `DrawPath` with the pen (its width `width` twips in `unit`), written to id 1 when it
/// is not the pen there.
fn write_line(item: &mut Item<'_>, paths: &[BezPath], pen: &Pen, width: f64, unit: Unit) -> bool {
    let pen = Pen { width: unit.of_twips(width) as f32, ..pen.clone() };
    for (i, p) in paths.iter().enumerate() {
        let Some(floats) = path::floats(p.iter(), Affine::IDENTITY, unit) else {
            continue;
        };
        let Some(n) = item.path(id::PATH, &floats) else {
            return false;
        };
        if i == 0 && !item.pen(&pen) {
            return false;
        }
        if !item.draw_path(id::PATH, n) {
            return false;
        }
    }
    true
}
