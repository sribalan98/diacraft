//! Update Alignment Box: a shape's frame made the box of what it draws, with nothing drawn moved on the page.
//!
//! [`update`] fits the shapes a command names and says why it left the others; [`follow_handle`] is the same fit when a control handle of a shape whose
//! `UpdateAlignBox` is 1 is let go. [`fit`] is the fit itself.

mod fit;

use std::collections::HashMap;

use diacraft_doc::{Document, ShapeRef, ShapeType, SheetRef};

pub(crate) use self::fit::Dragged;
use self::fit::Fit;
use crate::draw::Problem;
use crate::draw::layers::{self, Locks};
use crate::draw::protect::{CLEAR_LOCK, Passed, Why, locked_group_above, name_of, passed_words};
use crate::draw::read::Reader;
use crate::draw::scan;
use crate::draw::shapeops::MAX_OPERANDS;
use crate::draw::worked::Worked;

/// A shape the command left as it was, with the reason in words.
#[derive(Clone, Debug, PartialEq)]
pub struct Skipped {
    pub id: u32,
    pub why: String,
    /// Left because of a locked layer, which refuses a call as bad parameters when every shape is left.
    pub by_layer: bool,
}

/// What a command made of the shapes it was given, each list in the order the shapes were named.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Updated {
    /// The shapes whose frame was written.
    pub fitted: Vec<u32>,
    /// The shapes whose box fits already.
    pub unchanged: Vec<u32>,
    /// The shapes left as they were.
    pub skipped: Vec<Skipped>,
}

/// What one shape came to.
enum Answer {
    Fitted,
    Fits,
    Skipped(Skipped),
}

/// Why the shape at `at` is left before its paths are read: a lock, or a kind of shape that has no box of its own to fit.
fn left_as_it_is(doc: &Document, locks: &mut Locks, page: u32, id: u32, at: &ShapeRef) -> Result<Option<Skipped>, Problem> {
    let Some(shape) = doc.shape(at) else { return Err(Problem::failed("the shape went away")) };
    let skip = |why: String| Ok(Some(Skipped { id, why, by_layer: false }));
    let worked = Worked::new(doc);
    if let Some(layer) = locks.of(&worked, page, shape, || SheetRef::Shape(at.clone()))? {
        return Ok(Some(Skipped { id, why: layers::locked_words(id, &layer), by_layer: true }));
    }
    let reader = Reader::new(doc);
    let name = name_of(doc, at, id);
    if let Some(group) = locked_group_above(doc, &reader, at) {
        let words = passed_words(&[Passed { id, name, why: Why::InGroup { group } }], "changed").unwrap_or_default();
        return skip(format!("{words}{CLEAR_LOCK}"));
    }
    let sheet = SheetRef::Shape(at.clone());
    if reader.number(&sheet, "LockCalcWH") != 0.0 {
        return skip(format!("{name}: its box is kept by LockCalcWH{CLEAR_LOCK}"));
    }
    match shape.kind {
        ShapeType::Guide => skip(format!("{name} is a guide, which has no box of its own")),
        ShapeType::Foreign => skip(format!("{name} is a picture or an embedded object, whose box is its own")),
        _ if reader.is_one_d(&sheet) => skip(format!("{name} is a 1-D shape, whose box runs between its ends")),
        _ => Ok(None),
    }
}

/// One shape fitted, or left and why.
fn one(doc: &mut Document, locks: &mut Locks, page: u32, id: u32, at: &ShapeRef) -> Result<Answer, Problem> {
    if let Some(left) = left_as_it_is(doc, locks, page, id, at)? {
        return Ok(Answer::Skipped(left));
    }
    Ok(match fit::fit(doc, page, id, at, None)? {
        Fit::Fitted => Answer::Fitted,
        Fit::Fits => Answer::Fits,
        Fit::Left(why) => Answer::Skipped(Skipped { id, why, by_layer: false }),
    })
}

/// Fits the box of each shape `ids` of page `page` names (`shape.update_alignment_box`). The members of a group named with it are fitted before the
/// group. An `ID` that is not on the page is a bad call.
pub fn update(doc: &mut Document, page: u32, ids: &[u32]) -> Result<Updated, Problem> {
    let ids = scan::distinct(ids);
    if ids.len() > MAX_OPERANDS {
        return Err(Problem::bad(format!("Update Alignment Box takes at most {MAX_OPERANDS} shapes")));
    }
    let (_, shapes) = scan::named(doc, page, &ids)?;
    let mut locks = Locks::default();
    let mut answers: HashMap<u32, Answer> = HashMap::with_capacity(shapes.len());
    // In document order a shape's members follow it, so the last first fits the members before the group round them.
    for (id, at) in shapes.iter().rev() {
        answers.insert(*id, one(doc, &mut locks, page, *id, at)?);
    }
    let mut out = Updated::default();
    for id in ids {
        match answers.remove(&id) {
            Some(Answer::Fitted) => out.fitted.push(id),
            Some(Answer::Fits) => out.unchanged.push(id),
            Some(Answer::Skipped(left)) => out.skipped.push(left),
            None => {}
        }
    }
    Ok(out)
}

/// The fit that a control handle let go asks for (`UpdateAlignBox`): a shape the command would leave is left, and nothing is said. `dragged` is what the
/// drag put where it is, which the fit keeps there.
pub(crate) fn follow_handle(doc: &mut Document, page: u32, id: u32, at: &ShapeRef, dragged: Option<&Dragged>) -> Result<(), Problem> {
    let reader = Reader::new(doc);
    if reader.number(&SheetRef::Shape(at.clone()), "UpdateAlignBox") == 0.0 {
        return Ok(());
    }
    if left_as_it_is(doc, &mut Locks::default(), page, id, at)?.is_some() {
        return Ok(());
    }
    fit::fit(doc, page, id, at, dragged).map(|_| ())
}
