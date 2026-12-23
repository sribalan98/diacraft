//! The walk of the Spelling command: the next finding from a place, round the drawing and back to where it started.
//!
//! **A position** is a page, a shape and a character of its text. A call goes from `from` to `until`, goes on from the last page to the first once, and ends where it
//! began. It reads at most `budget` bytes of text and visits at most [`MAX_SHAPES_PER_CALL`] shapes; a call that spends them before a finding says so and gives the
//! position to go on from. A shape gone from under a position resumes at the start of the page that held it, and a page gone at the page now in its place.

use std::collections::HashSet;

use diacraft_doc::lang::Tag;
use diacraft_doc::{Document, ShapeRef};
use diacraft_proof::Kind;

use super::Proofing;
use super::passed::Place;
use super::scope::{Reading, Step, page_order, page_shapes};
use super::shape_text;

/// The most shapes one call visits.
pub const MAX_SHAPES_PER_CALL: usize = 50_000;
/// The bytes of text one call reads, when the caller names none.
pub(crate) const DEFAULT_WALK_BYTES: u64 = 1 << 20;
/// The fewest and the most bytes of text one call may read.
pub const MIN_WALK_BYTES: u64 = 64 << 10;
pub const MAX_WALK_BYTES: u64 = 16 << 20;

/// The most findings one [`collect`] gives.
pub(crate) const MAX_FINDINGS: usize = 10_000;

/// A place in the walk.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Position {
    /// The `ID` of the page.
    pub page: u32,
    /// The `ID` of the shape.
    pub id: u32,
    /// A character of the shape's text.
    pub at: usize,
    /// Which of the shapes with this `ID` on the page, from 0.
    pub nth: u32,
    /// The page's place in the walk's order, to resume from when the page has gone.
    pub page_index: usize,
    /// The walk has gone past the last page and on from the first.
    pub wrapped: bool,
}

/// One thing found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub page: u32,
    pub id: u32,
    pub nth: u32,
    /// The characters of the shape's text, as `shape.set_text` counts them.
    pub start: usize,
    pub end: usize,
    pub word: String,
    pub language: Option<Tag>,
    pub kind: Kind,
    /// The shape's text may not be edited.
    pub locked: bool,
}

/// The answer of one call.
#[derive(Clone, Debug, Default)]
pub struct Walked {
    pub found: Option<Found>,
    /// The call stopped at its budget: call again from `resume`.
    pub more: bool,
    /// Where to go on from, after a finding or at the budget.
    pub resume: Option<Position>,
    /// Where the walk ends: give it back with `resume`.
    pub until: Option<Position>,
}

/// What a call asks.
pub struct Ask<'a> {
    pub from: Option<&'a Position>,
    pub until: Option<&'a Position>,
    /// Bytes of text to read, held between [`MIN_WALK_BYTES`] and [`MAX_WALK_BYTES`].
    pub budget: u64,
}

/// The pages of the walk and the shapes of the ones looked at.
struct Pages<'a> {
    doc: &'a Document,
    order: Vec<u32>,
    kept: Option<(usize, Vec<Step>)>,
}

/// What a [`collect`] reads.
pub(crate) enum Within {
    /// Every page, in the walk's order.
    Drawing,
    /// One page.
    Page(u32),
    /// These shapes of one page.
    Shapes(u32, HashSet<ShapeRef>),
}

/// The findings of one call.
#[derive(Debug, Default)]
pub(crate) struct Collected {
    pub findings: Vec<Found>,
    /// The call stopped at its budget or at the most findings asked: call again from `resume`.
    pub more: bool,
    pub resume: Option<Position>,
}

impl Pages<'_> {
    /// The shapes of the page at `index` of the order.
    fn shapes(&mut self, index: usize) -> &[Step] {
        if self.kept.as_ref().is_none_or(|(kept, _)| *kept != index) {
            let shapes = self.order.get(index).map_or_else(Vec::new, |&page| page_shapes(self.doc, page));
            self.kept = Some((index, shapes));
        }
        self.kept.as_ref().map_or(&[], |(_, shapes)| shapes.as_slice())
    }

    /// The place of `position` in the order, as (page, shape, character).
    fn resolve(&mut self, position: &Position) -> (usize, usize, usize) {
        let Some(page) = self.order.iter().position(|&id| id == position.page) else {
            return (position.page_index.min(self.order.len()), 0, 0);
        };
        let shape = self.shapes(page).iter().position(|step| step.id == position.id && step.nth == position.nth);
        shape.map_or((page, 0, 0), |shape| (page, shape, position.at))
    }

    /// The position of the place (page, shape, character); a place past a page's shapes is the start of the next page.
    fn position(&mut self, mut page: usize, mut shape: usize, mut at: usize, wrapped: bool) -> Option<Position> {
        loop {
            let &id = self.order.get(page)?;
            if let Some(step) = self.shapes(page).get(shape) {
                return Some(Position { page: id, id: step.id, at, nth: step.nth, page_index: page, wrapped });
            }
            (page, shape, at) = (page.saturating_add(1), 0, 0);
        }
    }
}

/// The next finding of the walk.
pub(crate) fn next(doc: &Document, document: &Tag, proofing: &mut Proofing, ask: &Ask<'_>) -> Walked {
    let budget = ask.budget.clamp(MIN_WALK_BYTES, MAX_WALK_BYTES);
    let mut pages = Pages { doc, order: page_order(doc), kept: None };
    let start = ask.from.map_or((0, 0, 0), |from| pages.resolve(from));
    let until = ask.until.map_or(start, |until| pages.resolve(until));
    let until_position = pages.position(until.0, until.1, until.2, false).or_else(|| ask.until.cloned());
    let mut walked = Walked { until: until_position, ..Walked::default() };
    let mut reading = Reading::new(doc);
    let (mut page, mut shape, mut at) = start;
    let mut wrapped = ask.from.is_some_and(|from| from.wrapped);
    let (mut visited, mut bytes) = (0_usize, 0_u64);
    loop {
        if page >= pages.order.len() {
            if wrapped || pages.order.is_empty() {
                return walked;
            }
            (page, shape, at, wrapped) = (0, 0, 0, true);
            continue;
        }
        if wrapped && (page, shape, at) >= until {
            return walked;
        }
        let Some(step) = pages.shapes(page).get(shape).cloned() else {
            (page, shape, at) = (page.saturating_add(1), 0, 0);
            continue;
        };
        if visited >= MAX_SHAPES_PER_CALL || bytes >= budget {
            walked.more = true;
            walked.resume = pages.position(page, shape, at, wrapped);
            return walked;
        }
        visited += 1;
        proofing.count_shape();
        let Some(&page_id) = pages.order.get(page) else { return walked };
        if let Some(standing) = reading.standing(page_id, &step.at) {
            let text = shape_text::read(&reading.res, &step.at, document).at(Place { page: page_id, id: step.id, nth: step.nth });
            bytes = bytes.saturating_add(text.bytes);
            let checked = proofing.check_shape(&text);
            // After the walk went round, the start shape is read only up to where the walk began.
            let limit = (wrapped && (page, shape) == (until.0, until.1)).then_some(until.2);
            if let Some(finding) = checked.iter().find(|f| f.start >= at && limit.is_none_or(|limit| f.start < limit)) {
                walked.resume = pages.position(page, shape, finding.end, wrapped);
                walked.found = Some(Found {
                    page: page_id,
                    id: step.id,
                    nth: step.nth,
                    start: finding.start,
                    end: finding.end,
                    word: finding.word.clone(),
                    language: finding.language.clone(),
                    kind: finding.kind,
                    locked: standing.text_locked || standing.layer_locked,
                });
                return walked;
            }
        }
        (shape, at) = (shape.saturating_add(1), 0);
    }
}

/// Every finding of what `within` names, in the walk's order, from `from`: at most `max`, and at most `budget` bytes of text.
pub(crate) fn collect(
    doc: &Document,
    document: &Tag,
    proofing: &mut Proofing,
    within: &Within,
    from: Option<&Position>,
    max: usize,
    budget: u64,
) -> Collected {
    let budget = budget.clamp(MIN_WALK_BYTES, MAX_WALK_BYTES);
    let max = max.min(MAX_FINDINGS);
    let mut order = page_order(doc);
    if let Within::Page(page) | Within::Shapes(page, _) = within {
        order.retain(|id| id == page);
    }
    let mut pages = Pages { doc, order, kept: None };
    let start = from.map_or((0, 0, 0), |from| pages.resolve(from));
    let mut out = Collected::default();
    let mut reading = Reading::new(doc);
    let (mut page, mut shape, mut at) = start;
    let (mut visited, mut bytes) = (0_usize, 0_u64);
    while page < pages.order.len() {
        let Some(step) = pages.shapes(page).get(shape).cloned() else {
            (page, shape, at) = (page.saturating_add(1), 0, 0);
            continue;
        };
        if visited >= MAX_SHAPES_PER_CALL || bytes >= budget || out.findings.len() >= max {
            out.more = true;
            out.resume = pages.position(page, shape, at, false);
            return out;
        }
        let Some(&page_id) = pages.order.get(page) else { return out };
        let wanted = match within {
            Within::Shapes(_, shapes) => shapes.contains(&step.at),
            _ => true,
        };
        if wanted {
            visited += 1;
            proofing.count_shape();
            if let Some(standing) = reading.standing(page_id, &step.at) {
                let text = shape_text::read(&reading.res, &step.at, document).at(Place { page: page_id, id: step.id, nth: step.nth });
                bytes = bytes.saturating_add(text.bytes);
                for finding in proofing.check_shape(&text).into_iter().filter(|f| f.start >= at) {
                    if out.findings.len() >= max {
                        out.more = true;
                        out.resume = pages.position(page, shape, finding.start, false);
                        return out;
                    }
                    out.findings.push(Found {
                        page: page_id,
                        id: step.id,
                        nth: step.nth,
                        start: finding.start,
                        end: finding.end,
                        word: finding.word,
                        language: finding.language,
                        kind: finding.kind,
                        locked: standing.text_locked || standing.layer_locked,
                    });
                }
            }
        }
        (shape, at) = (shape.saturating_add(1), 0);
    }
    out
}
