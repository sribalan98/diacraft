//! The shapes of a metafile picture, made of the display list the picture is drawn from.
//!
//! Each item is one shape, the back one first, and a fill with the line drawn round it at once is one (`metafile/pieces.rs`). Paths and text are made by the maker the SVG reader uses
//! (`diacraft_svg::shapes`), bitmaps are picture shapes (`metafile/bitmaps.rs`), and what a clip or the edge of the frame hides is cut away or counted (`metafile/clips.rs`).
//!
//! **What it costs.** The reader of the metafile holds one picture to its own caps. The shapes and path segments of every picture of a call share the SVG reader's budgets, and the letters, the pixels
//! of bitmaps and the work of the path library have one of their own ([`Budget`]). What is certain to make too many shapes is refused before any is made.

mod bitmaps;
mod budget;
mod clips;
mod letters;
mod map;
mod notes;
mod outline;
mod pieces;
mod refusal;

use std::sync::Arc;

use craft_geom::FillRule;
use diacraft_doc::Shape;
use diacraft_metafile as mf;
use diacraft_render::bez_of;
use diacraft_svg::read::{Note, NoteKind};
use diacraft_svg::shapes::{Alt, Axes, Builder, Item, PX_PER_IN, Paint, ShapeItem, document_of, rules_differ};
use kurbo::{BezPath, Vec2};

use super::{Made, Place, Spent};
use crate::draw::{Problem, shapeops};
use bitmaps::Bitmaps;
pub(super) use budget::Budget;
use clips::{Clips, Held, Kept, Region, Sweeps};
use letters::Setter;
use map::Map;
pub(super) use notes::Notes;
use notes::Said;
use pieces::{Piece, What, pieces};
pub(super) use refusal::Refusal;

/// A picture being made into shapes.
struct Walk<'p, 's> {
    map: Map,
    /// The height of the viewport, in pixels.
    height: f64,
    clips: Clips<'p>,
    setter: Setter,
    bitmaps: Bitmaps,
    spent: &'s mut Spent,
    notes: Notes,
    shapes: Vec<Arc<Shape>>,
}

impl Walk<'_, '_> {
    /// Adds to what is spent the shapes and the segments that the outlines and bitmaps among `rest` are certain to make: those the boxes of their clips hold whole.
    fn certain(&mut self, rest: &[Piece<'_>]) {
        for piece in rest {
            let (shows, segments) = match &piece.what {
                What::Outline { path, line, .. } => {
                    let bez = bez_of(path);
                    let room = line.map_or_else(|| bez.control_box(), |line| outline::line_room(&bez, line));
                    let sized = !outline::is_a_point(&bez) && (line.is_some() || covers(&bez));
                    (sized && self.clips.holds(piece.clip, room), path.segs.len())
                }
                What::Bitmap(b) => (self.bitmaps.decodes(b) == Some(true) && self.clips.holds(piece.clip, bitmaps::room(b)), 0),
                What::Text(_) => (false, 0),
            };
            if shows {
                self.spent.shapes = self.spent.shapes.saturating_add(1);
                self.spent.segments = self.spent.segments.saturating_add(segments as u64);
            }
        }
    }

    /// Refuses a picture that is certain to make too much, before anything is made of it.
    fn refuse_early(&mut self, all: &[Piece<'_>]) -> Result<(), Problem> {
        let before = (self.spent.shapes, self.spent.segments);
        self.certain(all);
        self.spent.check()?;
        (self.spent.shapes, self.spent.segments) = before;
        Ok(())
    }

    fn piece(&mut self, piece: &Piece<'_>, maker: &mut Builder<'_>) -> Result<(), Refusal> {
        match &piece.what {
            What::Outline { path, fill, line } => self.outline(piece.clip, path, *fill, *line, maker),
            What::Bitmap(b) => self.bitmap(piece.clip, b, maker),
            What::Text(t) => self.text(piece.clip, t, maker),
        }
    }

    /// Counts a shape of `segments` segments about to be made.
    fn count(&mut self, segments: usize) {
        self.spent.shapes = self.spent.shapes.saturating_add(1);
        self.spent.segments = self.spent.segments.saturating_add(segments as u64);
    }

    fn make(&mut self, item: Item, maker: &mut Builder<'_>) -> Result<(), Refusal> {
        let shape = maker.make(item).map_err(|why| Refusal::Words(why.to_string()))?;
        self.shapes.push(Arc::new(shape));
        Ok(())
    }

    fn outline(
        &mut self,
        clip: u32,
        path: &mf::Path,
        fill: Option<&mf::Fill>,
        line: Option<&mf::Stroke>,
        maker: &mut Builder<'_>,
    ) -> Result<(), Refusal> {
        let mut bez = bez_of(path);
        if outline::is_a_point(&bez) || line.is_none() && !covers(&bez) {
            return Ok(());
        }
        let mut whole = true;
        match (fill, line) {
            (Some(fill), None) => match self.clips.fill(clip, &Region { path: bez.clone(), rule: rule_of(fill) }, &mut self.spent.metafiles.sweeps) {
                Kept::Whole => {}
                Kept::Nothing => return Ok(()),
                Kept::Cut(cut) => {
                    whole = false;
                    bez = cut;
                }
                Kept::Unknown => self.notes.add(Said::Clip),
            },
            (_, Some(line)) => {
                let exact = |clips: &Clips<'_>, sweeps: &mut Sweeps| {
                    let drawn = clips.line(&bez, line, sweeps)?;
                    let filled = fill.map(|fill| Region { path: bez.clone(), rule: rule_of(fill) });
                    Some(filled.into_iter().chain([drawn]).collect())
                };
                match self.clips.other(clip, outline::line_room(&bez, line), &mut self.spent.metafiles.sweeps, exact) {
                    Held::Whole => {}
                    Held::Nothing => return Ok(()),
                    Held::Cut => self.notes.add(Said::Clip),
                }
            }
            (None, None) => return Ok(()),
        }
        if !self.map.reaches(bez.control_box()) {
            self.notes.add(Said::TooFar);
            return Ok(());
        }
        let segments = bez.elements().len();
        self.count(segments);
        if self.spent.check().is_err() {
            return Ok(());
        }
        let ellipse = if whole { outline::ellipse_of(path) } else { None };
        if fill.is_some_and(|f| !f.even_odd) && whole && ellipse.is_none() && rules_differ(&bez) != Some(false) {
            self.notes.add(Said::Reader(NoteKind::FillRule));
        }
        let paint = Paint {
            fill: fill.and_then(|f| outline::ink(&f.paint, &self.map, &mut self.notes)),
            line: line.and_then(|l| outline::line(l, segments, &self.map, &mut self.notes)),
        };
        let ellipse = ellipse.map(|(centre, rx, ry)| (self.map.affine() * centre, Vec2::new(rx * self.map.x, 0.0), Vec2::new(0.0, ry * self.map.y)));
        let axes = Axes { x: Vec2::new(1.0, 0.0), mirrored: false };
        self.make(Item::Shape(Box::new(ShapeItem { path: self.map.affine() * bez, ellipse, axes, paint, alt: Alt::default() })), maker)
    }

    fn bitmap(&mut self, clip: u32, b: &mf::BitmapItem, maker: &mut Builder<'_>) -> Result<(), Refusal> {
        let room = bitmaps::room(b);
        let held = self.clips.other(clip, room, &mut self.spent.metafiles.sweeps, |_, _| Some(vec![bitmaps::region(b)]));
        if held == Held::Nothing {
            return Ok(());
        }
        if !self.map.reaches(room) {
            self.notes.add(Said::TooFar);
            return Ok(());
        }
        if self.bitmaps.decodes(b).is_none() {
            // The pixels are counted from the header, before anything is decoded.
            self.spent.metafiles.pixels = self.spent.metafiles.pixels.saturating_add(bitmaps::pixels(&b.image));
            self.spent.metafiles.check()?;
        }
        let id = maker.id().map_err(|why| Refusal::Words(why.to_string()))?;
        let Some(shape) = self.bitmaps.shape(id, b, &self.map, self.height, &mut self.notes) else { return Ok(()) };
        if held == Held::Cut {
            self.notes.add(Said::Clip);
        }
        self.count(0);
        self.shapes.push(Arc::new(shape));
        Ok(())
    }

    fn text(&mut self, clip: u32, t: &mf::TextItem, maker: &mut Builder<'_>) -> Result<(), Refusal> {
        // The letters are counted before they are set.
        self.spent.metafiles.letters = self.spent.metafiles.letters.saturating_add(t.text.chars().count() as u64);
        self.spent.metafiles.check()?;
        let Some(set) = self.setter.set(t, &mut self.notes) else { return Ok(()) };
        let setter = &mut self.setter;
        let held = self.clips.other(clip, set.room(), &mut self.spent.metafiles.sweeps, |_, _| Some(vec![setter.region(&set)]));
        if held == Held::Nothing {
            return Ok(());
        }
        if !self.map.reaches(set.room()) {
            self.notes.add(Said::TooFar);
            return Ok(());
        }
        if held == Held::Cut {
            self.notes.add(Said::Clip);
        }
        for item in set.items(&self.map, &mut self.notes) {
            self.count(if matches!(item, Item::Shape(_)) { 5 } else { 0 });
            self.make(item, maker)?;
        }
        Ok(())
    }
}

/// The rule a fill is filled by.
fn rule_of(fill: &mf::Fill) -> FillRule {
    if fill.even_odd { FillRule::EvenOdd } else { FillRule::NonZero }
}

/// Whether a path with no line shows anything: some figure of it covers an area.
fn covers(path: &BezPath) -> bool {
    !outline::is_a_point(path) && shapeops::may_cover_area(path)
}

/// Makes the shapes of the metafile in `bytes`, laid on `place`.
pub(super) fn read(bytes: &[u8], place: Place, spent: &mut Spent) -> Result<Made, Refusal> {
    let picture = mf::parse(bytes).map_err(|why| Refusal::Words(format!("it is {why}")))?;
    let map = Map::new(&picture, place).ok_or_else(|| Refusal::Words("its size is not one its metafile can be laid on".to_owned()))?;
    let size = (place.image.0 * PX_PER_IN, place.image.1 * PX_PER_IN);
    let all = pieces(&picture);
    let mut walk = Walk {
        map,
        height: size.1,
        clips: Clips::new(&picture),
        setter: Setter::default(),
        bitmaps: Bitmaps::default(),
        spent,
        notes: Notes::default(),
        shapes: Vec::new(),
    };
    walk.notes.report(&picture.report);
    walk.refuse_early(&all)?;
    let mut counted: Vec<Note> = Vec::new();
    let mut maker = Builder::new(size.1, &mut counted);
    for (n, piece) in all.iter().enumerate() {
        walk.piece(piece, &mut maker)?;
        if walk.spent.check().is_err() {
            // The words give the count of all that is certain to come, and not the first past the most.
            walk.certain(all.get(n.saturating_add(1)..).unwrap_or_default());
            walk.spent.check()?;
        }
    }
    let Walk { shapes, mut notes, .. } = walk;
    if shapes.is_empty() {
        return Err(Refusal::Words("its metafile draws nothing".to_owned()));
    }
    for Note { kind, count } in counted {
        notes.add_n(Said::Reader(kind), count);
    }
    let failed = |_| Refusal::Words("its shapes could not be put on a page".to_owned());
    let (document, ids) = document_of(shapes, size).map_err(failed)?;
    let page = document.pages.get(0).map_or(1, |p| p.id);
    Ok(Made { document, page, ids, notes })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/group/convert_group/metafile/tests.rs"]
mod tests;
