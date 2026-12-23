//! The shapes of a page as they are placed, one after another.

use super::super::Current;
use super::super::Problem;
use super::super::breaks::Breaks;
use super::super::breaks::delta_off;
use super::super::current;
use super::super::moving::{carry_out, moves_of};
use super::super::scope;
use super::super::scope::Alignment;
use super::super::scope::Closing;
use super::super::scope::Piece;
use super::super::spacing;
use super::super::spacing::Spaced;
use super::super::spacing::within_line;
use super::super::turn::overlap;
use super::super::turn::rect_at;
use super::Below;
use super::pair;
use super::pair::Lie;
use super::pair::Link;
use super::spots::Spots;
use super::stack;
use super::stack::Along;
use super::walk;
use super::walk::Step;
use crate::draw::move_lock::MoveLock;
use crate::draw::read::Reader;
use crate::draw::route::P;
use diacraft_doc::Document;
use diacraft_doc::SheetRef;
use std::collections::HashSet;

/// What [`autoalign`] did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Aligned {
    /// The joined shapes that could move: none for a selection that holds no joined shape.
    pub shapes: usize,
    /// The shapes that moved.
    pub moved: usize,
    /// The shapes on a locked layer that were left (the first of them).
    pub locked: Vec<u32>,
    /// The containers on a locked layer that were passed over.
    pub passed: Vec<u32>,
    /// How many shapes named are inside a group, and so are left to it.
    pub inside_groups: usize,
    /// Whether the document changed.
    pub changed: bool,
}

/// The shapes of a page as they are placed, one after another.
struct Placing<'a> {
    pieces: Vec<&'a Piece>,
    links: Vec<Link>,
    /// The shapes in the order they are placed.
    steps: Vec<Step>,
    /// For each shape, the line it takes from the leader of its stack of children.
    lined: Vec<Option<Along>>,
    /// What holds each shape where it is.
    stops: Vec<MoveLock>,
    /// The shapes to line up; `None` for all.
    selected: Option<&'a HashSet<u32>>,
    breaks: Option<(Breaks, f64)>,
    below: Below,
    spots: Spots,
    /// The link that reaches each shape.
    pub(super) by: Vec<Option<usize>>,
    /// The new middle of each shape, where it stands until it is placed.
    put: Vec<P>,
    /// Whether a shape is lined up itself, or below one that is: the others stay where they are.
    goes: Vec<bool>,
    done: Vec<bool>,
    /// The space between a shape and the one it follows, `None` for Auto Align.
    spaces: Option<P>,
    /// Whether a gap of more than four spaces is kept as it is: with nothing selected.
    limited: bool,
}

impl<'a> Placing<'a> {
    fn new(doc: &Document, page: u32, read: &'a Alignment, layout: &Current, avenue: P, spaced: bool) -> Result<Placing<'a>, Problem> {
        let pieces: Vec<&Piece> = read.pieces().collect();
        // With nothing selected a link longer than four spaces is not lined up; with a selection no link is too long.
        let limited = read.closing == Closing::UpToLine;
        let links = pair::links_of(read, limited.then_some(avenue));
        let steps = walk::walk(pieces.len(), &links);
        let lined = stack::stacks(&pieces, &links, &steps);
        let mut by = vec![None; pieces.len()];
        for step in &steps {
            if let Some(slot) = by.get_mut(step.shape) {
                *slot = step.by;
            }
        }
        let reader = Reader::new(doc);
        let free = read.scope.nodes.len();
        // A shape on a locked layer stays; the others stay along an axis their move lock holds.
        let stop =
            |(i, p): (usize, &&Piece)| if i < free { MoveLock::of(&reader, &SheetRef::Shape(p.at.clone())) } else { MoveLock { x: true, y: true } };
        let stops: Vec<MoveLock> = pieces.iter().enumerate().map(stop).collect();
        let mut boxes: Vec<_> = pieces.iter().map(|p| p.bounds()).collect();
        if !links.is_empty() {
            let going: HashSet<u32> = read.scope.nodes.iter().map(|n| n.id).collect();
            boxes.extend(scope::staying_boxes(doc, page, &going)?);
        }
        let selected = match &read.closing {
            Closing::Around(named) => Some(named),
            Closing::UpToLine | Closing::Every => None,
        };
        Ok(Placing {
            below: Below::new(&steps, &links, &stops),
            breaks: spacing::breaks_to_avoid(doc, page, layout),
            spots: Spots::new(boxes),
            put: pieces.iter().map(|p| p.centre).collect(),
            goes: vec![false; pieces.len()],
            done: vec![false; pieces.len()],
            by,
            spaces: spaced.then_some(avenue),
            limited,
            pieces,
            links,
            steps,
            lined,
            stops,
            selected,
        })
    }

    /// The new middle of each shape.
    fn places(&mut self) -> Vec<P> {
        for step in std::mem::take(&mut self.steps) {
            self.settle(step.shape);
        }
        std::mem::take(&mut self.put)
    }

    /// Places shape `n`, and first the children of its stack that stand between it and the leader, which the spacing is counted from.
    fn settle(&mut self, n: usize) {
        let mut chain = vec![n];
        while let Some(next) = chain.last().and_then(|&last| self.lined.get(last).copied().flatten()).map(|along| along.toward) {
            if self.done.get(next).copied().unwrap_or(true) || chain.len() > self.pieces.len() {
                break;
            }
            chain.push(next);
        }
        for shape in chain.into_iter().rev() {
            self.place(shape);
        }
    }

    /// Places shape `n` once: where its parent's place and the rules of Auto Align (and of the spacing) put it.
    fn place(&mut self, n: usize) {
        let Some(done) = self.done.get_mut(n).filter(|done| !**done) else { return };
        *done = true;
        let Some(piece) = self.pieces.get(n).copied() else { return };
        let chosen = self.selected.is_none_or(|ids| ids.contains(&piece.id));
        let parent = self.by.get(n).copied().flatten().and_then(|k| self.links.get(k)).copied();
        let follows = chosen || parent.is_some_and(|link| self.goes.get(link.from).copied().unwrap_or(false));
        let mut to = piece.centre;
        if let Some(link) = parent {
            to = self.placed_by_parent(piece, &link, chosen);
        }
        if follows {
            to = self.off_breaks(n, piece, to);
        }
        if let (Some(place), Some(go)) = (self.put.get_mut(n), self.goes.get_mut(n)) {
            (*place, *go) = (to, follows);
        }
        self.spots.go(n, rect_at(to, piece.size));
    }

    /// The place of a shape from the place of its parent: its old offset from the parent, with the line of its stack of children taken from the leader (`stack`) and the
    /// part across the link made straight when the shape is to be lined up (`align`) and is near enough to its parent, and, for Auto Align & Space, the distance along the link made one
    /// space. Where that would put it on another shape it takes the place without the spacing, and then its offset.
    fn placed_by_parent(&mut self, piece: &Piece, link: &Link, align: bool) -> P {
        let (Some(parent), Some(&at)) = (self.pieces.get(link.from).copied(), self.put.get(link.from)) else { return piece.centre };
        let kept = self.held(link.to, piece, (at.0 + piece.centre.0 - parent.centre.0, at.1 + piece.centre.1 - parent.centre.1));
        if !align {
            return kept;
        }
        let along = self.lined.get(link.to).copied().flatten();
        let base = along.and_then(|a| self.put.get(a.leader).map(|lead| if a.column { (lead.0, kept.1) } else { (kept.0, lead.1) })).unwrap_or(kept);
        let aligned = self.held(
            link.to,
            piece,
            match (link.lie, link.far) {
                (Lie::Level, false) => (base.0, at.1),
                (Lie::Upright, false) => (at.0, base.1),
                _ => base,
            },
        );
        let settled = self.spaced(link, piece, along, aligned);
        let below = &self.below;
        for (k, to) in [settled, aligned].into_iter().enumerate() {
            if k == 1 && to == settled {
                break;
            }
            if to == kept || !self.spots.comes_to_lie(link.to, rect_at(to, piece.size), |other| below.follows(link.to, other)) {
                return to;
            }
        }
        kept
    }

    /// The place `aligned` of a shape, one space from the shape it follows along the link: from its parent at `at`, or, in a stack of children, from the child of the stack
    /// next to it on the way to the leader. A shape on a slant is brought one space along both axes. Auto Align leaves the place as it is.
    fn spaced(&self, link: &Link, piece: &Piece, along: Option<Along>, aligned: P) -> P {
        let (Some(space), Some(parent), Some(&at)) = (self.spaces, self.pieces.get(link.from).copied(), self.put.get(link.from)) else {
            return aligned;
        };
        let to = match along {
            Some(Along { toward, column, .. }) => {
                let (Some(next), Some(&there)) = (self.pieces.get(toward).copied(), self.put.get(toward)) else { return aligned };
                if column {
                    (aligned.0, self.apart(1, piece, next, there.1, space.1))
                } else {
                    (self.apart(0, piece, next, there.0, space.0), aligned.1)
                }
            }
            None => match link.lie {
                Lie::Level => (self.apart(0, piece, parent, at.0, space.0), aligned.1),
                Lie::Upright => (aligned.0, self.apart(1, piece, parent, at.1, space.1)),
                Lie::Slanted if overlap(parent.extent(), piece.extent()) => aligned,
                Lie::Slanted => (self.apart(0, piece, parent, at.0, space.0), self.apart(1, piece, parent, at.1, space.1)),
            },
        };
        self.held(link.to, piece, to)
    }

    /// The middle of `child` along `axis` (0 across, 1 up and down) when it is one `space` from `other`, now with its middle at `other_at`, on the side of it where `child` stands. With
    /// nothing selected a gap of more than four spaces is kept: the child goes as far as `other` did.
    fn apart(&self, axis: usize, child: &Piece, other: &Piece, other_at: f64, space: f64) -> f64 {
        let (c, o) = (child.extent(), other.extent());
        let (c_mid, o_mid, c_lo, c_hi, o_lo, o_hi) =
            if axis == 0 { (child.centre.0, other.centre.0, c.0, c.2, o.0, o.2) } else { (child.centre.1, other.centre.1, c.1, c.3, o.1, o.3) };
        let shift = other_at - o_mid;
        let high = c_mid >= o_mid;
        let gap = if high { c_lo - o_hi } else { o_lo - c_hi };
        if self.limited && !within_line(gap, space) {
            return c_mid + shift;
        }
        if high { o_hi + shift + space - (c_lo - c_mid) } else { o_lo + shift - space - (c_hi - c_mid) }
    }

    /// The place `to`, with each axis that holds shape `n` left as it was.
    fn held(&self, n: usize, piece: &Piece, to: P) -> P {
        let stop = self.stops.get(n).copied().unwrap_or(MoveLock::NONE);
        (if stop.x { piece.centre.0 } else { to.0 }, if stop.y { piece.centre.1 } else { to.1 })
    }

    /// The place `to`, off a page break that would run across the shape there, when the page says to avoid them.
    fn off_breaks(&self, n: usize, piece: &Piece, to: P) -> P {
        let Some((breaks, margin)) = &self.breaks else { return to };
        let there = piece.moved((to.0 - piece.centre.0, to.1 - piece.centre.1));
        let Some(d) = delta_off(&there, breaks, *margin) else { return to };
        self.held(n, piece, (to.0 + d.0, to.1 + d.1))
    }
}

/// Lines up the shapes `ids` of page `page` (`None`: every shape of it that connectors join) with the shapes their connectors come from, as one edit. One that moves nothing leaves the
/// document as it was.
pub fn autoalign(doc: &mut Document, page: u32, ids: Option<&[u32]>) -> Result<Aligned, Problem> {
    let before = doc.clone();
    let read = scope::read_alignment(doc, page, ids)?;
    let layout = current(doc, page)?;
    let places = Placing::new(doc, page, &read, &layout, layout.avenue, false)?.places();
    let paths = moves_of(&read.scope, &places)?;
    let passed = carry_out(doc, page, &before, &paths, &[], false)?;
    Ok(Aligned {
        shapes: read.scope.nodes.len(),
        moved: paths.len(),
        passed,
        locked: read.scope.locked,
        inside_groups: read.scope.inside_groups,
        changed: *doc != before,
    })
}

/// [`autoalign`], and each shape one space from the shape it follows, as one edit. `gap` is as [`spacing::autospace`] takes it. The answer holds no columns and no rows:
/// the spacing is along the connectors.
pub fn autoalign_space(doc: &mut Document, page: u32, ids: Option<&[u32]>, gap: (Option<f64>, Option<f64>)) -> Result<Spaced, Problem> {
    let before = doc.clone();
    let read = scope::read_alignment(doc, page, ids)?;
    let layout = current(doc, page)?;
    let gap = spacing::gap_of(&layout, gap)?;
    let places = Placing::new(doc, page, &read, &layout, gap, true)?.places();
    let paths = moves_of(&read.scope, &places)?;
    let passed = carry_out(doc, page, &before, &paths, &[], false)?;
    Ok(Spaced {
        shapes: read.scope.nodes.len(),
        moved: paths.len(),
        gap,
        columns: 0,
        rows: 0,
        passed,
        locked: read.scope.locked.clone(),
        inside_groups: read.scope.inside_groups,
        changed: *doc != before,
    })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/relayout/align/placing/tests.rs"]
mod tests;
