//! Which segments and shapes the pointer came near last: the sources the extension lines run out from ( `docs/commands/page.md`, "Extension lines").
//!
//! A source is the segment the pointer came within the Extensions strength of, with the place of it the pointer was nearest to, or the shape whose
//! alignment box it came as near to or inside, for the lines of that box. The last [`MAX_HOVERED`] are held, so that the lines stay while the pointer
//! goes along them and the lines of different shapes cross; the pointer sliding along a segment moves the place of its source and makes no second
//! one. The oldest gives way, but not one whose line the pointer is on: a line that is followed past other shapes is not lost to them, and it stays
//! where it is (`ON_SEGMENT`). A source goes when its shape is gone, hidden or moving, or draws nothing any more where the place was. A look reads
//! the outlines of the shapes whose box the pointer is in (within reach) and of those held, at most [`MAX_OUTLINE_SHAPES`], each once, under the
//! budget of a query, and weighs at most `MAX_WEIGHED` pieces of them, whatever the page holds.

mod hovered;
mod lines;

pub use hovered::Hovered;

pub(in crate::snap) use lines::Lines;

use std::rc::Rc;

use diacraft_doc::Document;
use kurbo::Point;

use super::segment::{Segment, segments};
use super::{Extension, MAX_WEIGHED, Shape, nearest, offered, offers_of};
use crate::draw::Reader;
use crate::snap::geometry::Budget;
use crate::snap::index::{Item, P, Rect};
use crate::snap::offers::{Form, Kind, Offer};
use crate::snap::{DEFAULT_ZOOM, MAX_CANDIDATES, MAX_OUTLINE_SHAPES, SnapPage, SnapSettings, takes_zoom};

/// The most sources whose extension lines are offered at once.
pub const MAX_HOVERED: usize = 3;

/// How near a segment, in screen pixels, the pointer follows the segment and not a line out of it. **A line that is followed stays where it is**: the
/// tangent runs through the place of the curve the pointer was nearest to, so that place moves with the pointer along the curve and not along the
/// tangent; it stays once the pointer is nearer to a line of the segment than to the segment, beyond this.
const ON_SEGMENT: f64 = 2.0;

/// How far from its segment the place of a source may lie, in paper inches: it is held to a millionth of an inch.
const ON_OUTLINE: f64 = 1.0e-5;

/// A shape the pointer came near, and where.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Over {
    /// The shape's `ID`.
    pub shape: u32,
    /// The place of its outline the pointer was nearest to, or the pointer's own place in or near its box, in paper inches.
    pub at: P,
}

/// One of the sources.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Source {
    over: Over,
    /// Whether the place was found on a segment of the shape.
    traced: bool,
}

/// What a look cost.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Looked {
    /// The shapes looked at to find those under the pointer.
    pub examined: usize,
    /// The shapes whose outlines were read.
    pub outlined: usize,
    /// The pieces of outline whose nearest place was worked out.
    pub weighed: usize,
    /// Whether something was left out for what it costs.
    pub truncated: bool,
}

/// A look at the shapes of a page: what it is asked with, and what it spends.
struct Look<'a> {
    doc: &'a Document,
    page: &'a SnapPage,
    settings: &'a SnapSettings,
    moving: &'a [u32],
    /// The reach of an extension line, in paper inches.
    reach: f64,
    budget: Budget,
    looked: Looked,
    /// The segments of the shapes read so far, by `ID`.
    read: Vec<(u32, Rc<[Segment]>)>,
}

/// A source held before a look, as the shape is now.
struct Held {
    source: Source,
    /// The segments of its shape that its place is on: more than one at a corner, none for a source of the box alone.
    on: Vec<usize>,
    /// How far the pointer is from the nearest of its lines, in paper inches, and from the nearest of those out of its segments.
    off: f64,
    off_segment: f64,
}

/// What the sources offer for a place, and what is shown of it.
#[derive(Debug, Default)]
pub(in crate::snap) struct Offered {
    pub offers: Vec<Offer>,
    /// The newest source's, the first of `offers`: they show as stubs.
    pub newest: usize,
    /// Whether something was left out for what it costs.
    pub cut: bool,
}

impl<'a> Look<'a> {
    fn new(doc: &'a Document, page: &'a SnapPage, settings: &'a SnapSettings, moving: &'a [u32], reach: f64) -> Look<'a> {
        Look { doc, page, settings, moving, reach, budget: Budget::new(), looked: Looked::default(), read: Vec::new() }
    }

    /// Whether the shape may be a source: it draws a line, does not move, and is on no layer that hides it or lets nothing snap to it.
    fn offers(&self, item: &Item) -> bool {
        item.line && !self.moving.contains(&item.id) && !self.page.lines(self.doc).barred.contains(&item.id)
    }

    /// The shape `id`, and whether it has an alignment box of its own.
    fn find(&self, id: u32) -> Option<(&'a Item, bool)> {
        let boxed = self.page.shapes(self.doc).find(id).map(|item| (item, true));
        boxed.or_else(|| self.page.lines(self.doc).index.find(id).map(|item| (item, false))).filter(|(item, _)| self.offers(item))
    }

    /// The segments of the shape at `item`; none when the outlines of as many shapes as may be were read.
    fn segments(&mut self, item: &Item) -> Rc<[Segment]> {
        if let Some((_, segments)) = self.read.iter().find(|(id, _)| *id == item.id) {
            return segments.clone();
        }
        if self.looked.outlined >= MAX_OUTLINE_SHAPES {
            self.looked.truncated = true;
            return Rc::default();
        }
        self.looked.outlined += 1;
        let (found, cut) = segments(&Reader::new(self.doc), &item.at, self.page.k, &mut self.budget);
        self.looked.truncated |= cut;
        let found: Rc<[Segment]> = found.into();
        self.read.push((item.id, found.clone()));
        found
    }

    /// How far from its shape the place of `source` may lie.
    fn slack(&self, source: &Source) -> f64 {
        if source.traced { ON_OUTLINE } else { self.reach }
    }

    /// What `source` offers for a place at `p`.
    fn offers_of(&mut self, source: &Source, p: Point) -> Vec<Offer> {
        let Some((item, boxed)) = self.find(source.over.shape) else { return Vec::new() };
        let (segments, slack) = (self.segments(item), self.slack(source));
        let shape = Shape { item, boxed, segments: &segments };
        let at = Point::new(source.over.at.0, source.over.at.1);
        let offers = offers_of(&shape, at, p, slack, self.settings, &mut self.looked.weighed);
        self.looked.truncated |= self.looked.weighed >= MAX_WEIGHED;
        offers
    }

    /// The source as its shape is now, the pointer being at `p`; `None` once there is nothing left of it.
    fn held(&mut self, source: Source, p: Point) -> Option<Held> {
        let (item, boxed) = self.find(source.over.shape)?;
        let (segments, slack) = (self.segments(item), self.slack(&source));
        let at = Point::new(source.over.at.0, source.over.at.1);
        let on: Vec<usize> = nearest(&segments, at, slack, &mut self.looked.weighed).into_iter().map(|(i, ..)| i).collect();
        if on.is_empty() && (source.traced || !boxed || box_of(item).distance_to(source.over.at) > self.reach) {
            return None;
        }
        let offers = self.offers_of(&source, p);
        let off = |counts: &dyn Fn(&Offer) -> bool| {
            let lines = offers.iter().filter(|offer| !matches!(offer.form, Form::Place(_)) && counts(offer));
            lines.filter_map(|offer| offer.form.nearest(p)).map(|at| (at - p).hypot()).fold(f64::INFINITY, f64::min)
        };
        let of_box = |offer: &Offer| matches!(offer.kind, Kind::Extension(Extension::AlignmentBox | Extension::CentreAxis));
        let (any, of_segment) = (off(&|_| true), off(&|offer| !of_box(offer)));
        Some(Held { source, on, off: any, off_segment: of_segment })
    }

    /// The shapes whose box, as wide again as the reach on every side, holds `p`: those with an alignment box, then the lines.
    fn near(&mut self, p: P) -> Vec<(&'a Item, bool)> {
        let (doc, page) = (self.doc, self.page);
        let window = Rect { x0: p.0, y0: p.1, x1: p.0, y1: p.1 }.grown(self.reach);
        let mut out = Vec::new();
        for (index, boxed) in [(page.shapes(doc), true), (&page.lines(doc).index, false)] {
            let found = index.gather(&window, MAX_CANDIDATES, &|_| false);
            self.looked.examined += found.examined;
            self.looked.truncated |= found.cut || index.truncated;
            out.extend(found.items.into_iter().filter(|item| self.offers(item)).map(|item| (item, boxed)));
        }
        out
    }

    /// The segment the pointer at `at` is nearest to, within reach: the shape and the place of it, how far off it is, and the segments that meet there.
    fn nearest(&mut self, near: &[(&'a Item, bool)], at: P) -> Option<(Over, f64, Vec<usize>)> {
        let p = Point::new(at.0, at.1);
        let mut best: Option<(Over, f64, Vec<usize>)> = None;
        for (item, _) in near {
            let within = best.as_ref().map_or(self.reach, |(_, off, _)| *off);
            let segments = self.segments(item);
            let found = nearest(&segments, p, within, &mut self.looked.weighed);
            if let Some((_, _, place)) = found.first()
                && best.as_ref().is_none_or(|(_, off, _)| place.distance < *off)
            {
                let over = Over { shape: item.id, at: (sent(place.at.x), sent(place.at.y)) };
                best = Some((over, place.distance, found.iter().map(|(i, ..)| *i).collect()));
            }
        }
        best
    }

    /// The shape whose alignment box the pointer at `at` is in or nearest to, the one on top of several, when the settings have a line of the box on.
    fn boxed(&self, near: &[(&'a Item, bool)], at: P) -> Option<&'a Item> {
        if !(self.settings.ext_alignment_box || self.settings.ext_centre_axes) {
            return None;
        }
        let boxes = near.iter().filter(|(_, boxed)| *boxed).map(|(item, _)| (box_of(item).distance_to(at), *item));
        let best = boxes.filter(|(off, _)| *off <= self.reach).min_by(|a, b| a.0.total_cmp(&b.0).then_with(|| b.1.at.path.cmp(&a.1.at.path)));
        best.map(|(_, item)| item)
    }
}

/// The upright box round the shape (the smallest round a turned one).
pub(super) fn box_of(item: &Item) -> Rect {
    item.path_box.unwrap_or(item.bbox)
}

/// A length as a caller sends it: to a millionth of an inch.
fn sent(v: f64) -> f64 {
    (v * 1.0e6).round() / 1.0e6
}

/// Puts `source` first among those held: the oldest whose line the pointer is not on (within `reach`) gives way to it.
fn newest(source: Source, mut held: Vec<Held>, reach: f64) -> Hovered {
    while held.len() >= MAX_HOVERED {
        let oldest = held.iter().rposition(|h| h.off > reach).unwrap_or(held.len() - 1);
        held.remove(oldest);
    }
    Hovered::of(std::iter::once(source).chain(held.iter().map(|h| h.source)))
}

/// The sources of the extension lines once the pointer is at `at` (paper inches), `before` being those until then; `moving` are the shapes that move, which offer no line. None
/// while the settings or the page offer no extension line. → them, and what the look cost.
pub fn hover(doc: &Document, page: &SnapPage, settings: &SnapSettings, before: Hovered, at: P, zoom: f64, moving: &[u32]) -> (Hovered, Looked) {
    if !offered(settings, page.inhibit) || !(at.0.is_finite() && at.1.is_finite()) {
        return (Hovered::default(), Looked::default());
    }
    let zoom = if takes_zoom(zoom) { zoom } else { DEFAULT_ZOOM };
    let reach = f64::from(settings.strength.extensions) / zoom;
    let mut look = Look::new(doc, page, settings, moving, reach);
    let mut held: Vec<Held> = before.sources().filter_map(|source| look.held(source, Point::new(at.0, at.1))).collect();
    let near = look.near(at);
    let hovered = if let Some((over, off, on)) = look.nearest(&near, at) {
        // The pointer on a line out of the segment is not on the segment, though it is near: the source stays as it is.
        let followed = held
            .iter()
            .position(|h| h.source.over.shape == over.shape && h.on.iter().any(|i| on.contains(i)) && off * zoom > ON_SEGMENT && h.off_segment < off);
        let source = followed.map_or(Source { over, traced: true }, |i| held.remove(i).source);
        // The source of the same segment, and one of the box alone, are this one now. A corner is of both its sides, and a side does not take its place.
        held.retain(|h| h.source.over.shape != over.shape || !h.on.iter().all(|i| on.contains(i)));
        newest(source, held, reach)
    } else if let Some(item) = look.boxed(&near, at).filter(|item| !held.iter().any(|h| h.source.over.shape == item.id)) {
        newest(Source { over: Over { shape: item.id, at: (sent(at.0), sent(at.1)) }, traced: false }, held, reach)
    } else {
        Hovered::of(held.iter().map(|h| h.source))
    };
    (hovered, look.looked)
}

/// What the sources `hovered` offer for a place at `p`, `reach` being how far an extension line pulls, in paper inches.
pub(in crate::snap) fn offers(
    (doc, page, settings): (&Document, &SnapPage, &SnapSettings),
    hovered: &Hovered,
    p: Point,
    reach: f64,
    moving: &[u32],
) -> Offered {
    let mut look = Look::new(doc, page, settings, moving, reach);
    let mut out = Offered::default();
    for (i, source) in hovered.sources().enumerate() {
        for offer in look.offers_of(&source, p) {
            // Two segments of one shape offer the lines of its box once.
            if !out.offers.contains(&offer) {
                out.offers.push(offer);
            }
        }
        if i == 0 && !hovered.quiet {
            out.newest = out.offers.len();
        }
    }
    out.cut = look.looked.truncated;
    out
}
