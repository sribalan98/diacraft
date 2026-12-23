//! Dropping a master on a page of another drawing scale: the range of eight. A scale is `PageScale` over
//! `DrawingScale`, the ratio *r* is the master's over the page's, and *k* is the greater of *r* and 1/*r*. Within the range (*k* up to 8)
//! the instance keeps the master's size in drawing units and nothing is written; beyond it the drop writes
//! `DropOnPageScale` = *r*, and `Width` and `Height` as the master's times *r*.
//!
//! The rules are in `docs/commands/stencils.md`, "Dropping a master on a page of another drawing scale": size formulas, a
//! one-dimensional master (DROPSCALE-1D-1), the members, what is never written, unusable scales,
//! the bounds ([`MAX_COORD`]) and what is not a drop (
//! [`Follow::Never`]). The function that tells within from beyond ([`class_of`]) and the ones that read a scale ([`usable_length`], [`scale_of`]) are
//! small, pure and total.

mod writes;

pub use writes::Follow;

pub(crate) use writes::{Writes, exact_length, factor_cell, size_cells};

use diacraft_calc::Changes;
use diacraft_doc::{Cell, CellAddr, Document, Shape, ShapeRef, SheetRef, Value};

use crate::draw::read::{Pose, Reader};
use crate::draw::worked::Worked;
use crate::draw::{MAX_COORD, Problem, checked, shape_mut};
use crate::stencil::number_text;

/// The factor of the range of eight: scales that differ by more than this are beyond it.
pub const RANGE: f64 = 8.0;

/// The relative amount above [`RANGE`] that still counts as within it.
pub(crate) const EDGE_TOLERANCE: f64 = 1.0e-9;

/// The greatest ratio, either way, that is within the range.
const LIMIT: f64 = RANGE * (1.0 + EDGE_TOLERANCE);

/// Two places or sizes closer than this are the same.
const EPS: f64 = 1.0e-9;

/// Which side of the range of eight a ratio of scales is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// *k* is 8 or less (the edge counts a little over): the drawing size is kept and nothing is written.
    Within,
    /// *k* is more than 8: the paper size is kept.
    Beyond,
}

/// What a drop makes of the two scales.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Scaling {
    /// *r*, when the scales make a usable ratio and the drop is beyond the range; 1 otherwise.
    ratio: f64,
    beyond: bool,
    /// Why a ratio that could not be used was left unused: said in the answer.
    note: Option<String>,
}

impl Scaling {
    /// A drop that follows no scale.
    pub(crate) fn none() -> Scaling {
        Scaling { ratio: 1.0, beyond: false, note: None }
    }

    /// What dropping master `master` on page `page` of `doc` makes of the two scales.
    pub(crate) fn read(doc: &Document, page: u32, master: u32) -> Scaling {
        let worked = Worked::new(doc);
        Scaling::of(scale_read(&worked, &SheetRef::Master(master)), scale_read(&worked, &SheetRef::Page(page)))
    }

    /// The scaling of a master at scale `of_master` dropped on a page at scale `of_page`.
    pub(crate) fn of(of_master: f64, of_page: f64) -> Scaling {
        let ratio = of_master / of_page;
        if !(ratio.is_finite() && ratio > 0.0) {
            return Scaling {
                ratio: 1.0,
                beyond: false,
                note: Some(
                    "the master was dropped at its own size, not scaled to the page's drawing scale: the ratio of the master's drawing scale to the page's is not a number a size can be made from"
                        .to_owned(),
                ),
            };
        }
        match class_of(ratio) {
            Class::Within => Scaling { ratio: 1.0, beyond: false, note: None },
            Class::Beyond => Scaling { ratio, beyond: true, note: None },
        }
    }

    /// Whether the drop is beyond the range: the paper size is kept.
    pub(crate) fn beyond(&self) -> bool {
        self.beyond
    }

    /// *r*, the factor of a drop beyond the range.
    pub(crate) fn factor(&self) -> Option<f64> {
        self.beyond.then_some(self.ratio)
    }

    /// The words of a ratio that was left unused, if it was.
    pub(crate) fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }

    /// `value` as a drop beyond the range makes it: the value times *r*; unchanged for a drop that is not. `None` when the result is not a finite number within [`MAX_COORD`].
    pub(crate) fn scale(&self, value: f64) -> Option<f64> {
        if !self.beyond {
            return Some(value);
        }
        fits(value * self.ratio)
    }

    /// The drop as within the range, with words that say why: a size, end or factor of the scaled drop would not be a usable number.
    pub(crate) fn too_big(&self) -> Scaling {
        Scaling {
            ratio: 1.0,
            beyond: false,
            note: Some(format!(
                "the master was dropped at its own size, not scaled to the page's drawing scale: the ratio of the master's drawing scale to the page's is {:e}, which would make a size that is not a number within {MAX_COORD:e}",
                self.ratio
            )),
        }
    }
}

/// Whether the ratio `ratio` of the master's drawing scale to the page's is beyond the range of eight, either way (`ratio` above 8, or below an eighth). Total: a ratio that is
/// not a finite number above 0 is [`Class::Within`], and so is one that is 8 or a hair above. It divides nothing, so a ratio too small to invert is beyond.
pub fn class_of(ratio: f64) -> Class {
    if !ratio.is_finite() || ratio <= 0.0 {
        return Class::Within;
    }
    if ratio > LIMIT || ratio * LIMIT < 1.0 { Class::Beyond } else { Class::Within }
}

/// A length of a page sheet as a scale reads it: the number when it is finite and more than 0, and one inch for a cell that is absent, 0, negative or not
/// a number.
pub fn usable_length(value: Option<f64>) -> f64 {
    match value {
        Some(n) if n.is_finite() && n > 0.0 => n,
        _ => 1.0,
    }
}

/// A sheet's drawing scale: its `PageScale` over its `DrawingScale`, each read by [`usable_length`]. It can overflow or underflow to a number that is not a usable ratio; the caller
/// of `Scaling::of` says so in words.
pub fn scale_of(paper: Option<f64>, drawing: Option<f64>) -> f64 {
    usable_length(paper) / usable_length(drawing)
}

/// The size, in drawing units, of a built-in master (drawn at 1:1) of `width` by `height` dropped on a page of `k` drawing units to a paper inch, **for a drop that is made by code
/// and not by an instance of the master** (BPMN's Pool, `cmd/containers/swimlane.rs`): the master's own size within the range of eight, and beyond it its size on paper, which is its times the ratio,
/// `k`; a size that would not be a usable number is the master's own, as the drop does. The command and the preview of the window take it from here.
pub(crate) fn built_in_size(width: f64, height: f64, k: f64) -> (f64, f64) {
    built_in_fit(width, height, k).0
}

/// [`built_in_size`] and **the drawing units that one inch of the master's measure comes to in it**: 1 for the master's own size within the range (a master is drawn at
/// 1:1, so its inch is a drawing unit there), and the ratio, `k`, for its size on paper beyond the range. A least length the master's own figure holds (0.4 inch for a lane of BPMN's
/// Pool) is held to the size in that unit and not in the page's: at 1:8 the pool is 2 drawing units tall, and 0.4 times the 8 drawing units to a paper inch is more than that, which refused
/// the drop.
pub(crate) fn built_in_fit(width: f64, height: f64, k: f64) -> ((f64, f64), f64) {
    let scaling = Scaling::of(1.0, 1.0 / k);
    match (scaling.beyond(), scaling.scale(width), scaling.scale(height)) {
        (true, Some(width), Some(height)) => ((width, height), scaling.ratio),
        _ => ((width, height), 1.0),
    }
}

/// `value` when it is a finite number within [`MAX_COORD`] of 0.
fn fits(value: f64) -> Option<f64> {
    (value.is_finite() && value.abs() <= MAX_COORD).then_some(value)
}

/// The scale of the sheet `sheet` (a page's, or a master's page sheet): `PageScale` over `DrawingScale`, each read by [`usable_length`].
fn scale_read(worked: &Worked<'_>, sheet: &SheetRef) -> f64 {
    // A cell that holds a formula and no saved value is what the formula works out to, as the picture reads it.
    let read = |name: &str| worked.number_named(sheet, name);
    scale_of(read("PageScale"), read("DrawingScale"))
}

/// Works out again what reads `cells`, or says why that cannot be done.
pub(crate) fn recalculate(doc: &mut Document, page: u32, changed: Vec<(SheetRef, CellAddr)>) -> Result<(), Problem> {
    if changed.is_empty() {
        return Ok(());
    }
    crate::draw::settle::commit(doc, page, &Changes { cells: changed, ..Changes::default() })
}

/// After a drop beyond the range wrote `names` on the top-level shape `id`: works out again what reads them, and, for a two-dimensional shape, puts the pin where the new box has
/// its middle at `centre` (the local pin is the master's formula, which follows the size by whatever it is: the drop never writes it).
pub(crate) fn settle(doc: &mut Document, page: u32, id: u32, centre: Option<(f64, f64)>, names: &[&'static str]) -> Result<(), Problem> {
    let at = crate::draw::page_index::find_shape(doc, page, id).ok_or_else(|| Problem::failed("the new shape went away"))?;
    recalculate(doc, page, names.iter().map(|name| (SheetRef::Shape(at.clone()), CellAddr::direct(name))).collect())?;
    match centre {
        Some(centre) => recentre(doc, page, &at, centre),
        None => Ok(()),
    }
}

/// Puts the pin of the top-level shape at `at` where the middle of its box is at (`x`, `y`): the offset from the pin to the middle, carried through the shape's turn and flips, is
/// what the pin is moved by. Nothing is written when the pin is there.
pub(crate) fn recentre(doc: &mut Document, page: u32, at: &ShapeRef, (x, y): (f64, f64)) -> Result<(), Problem> {
    let ((want_x, want_y), (pin_x, pin_y)) = {
        let reader = Reader::new(doc);
        let sheet = SheetRef::Shape(at.clone());
        let (width, height) = (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
        let pose = reader.pose(&sheet);
        let offset = Pose { pin: (0.0, 0.0), ..pose }.up((width / 2.0, height / 2.0));
        ((x - offset.0, y - offset.1), pose.pin)
    };
    if (want_x - pin_x).abs() <= EPS && (want_y - pin_y).abs() <= EPS {
        return Ok(());
    }
    let (want_x, want_y) = (checked("x", want_x)?, checked("y", want_y)?);
    let shape: &mut Shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the new shape went away"))?;
    let mut counted = shape.counted_sheet();
    for (name, value) in [("PinX", want_x), ("PinY", want_y)] {
        counted
            .set_cell(&CellAddr::direct(name), Cell::constant(Value::from_text(&number_text(value))).with_unit("IN"))
            .map_err(|e| Problem::failed(e.to_string()))?;
    }
    recalculate(doc, page, vec![(SheetRef::Shape(at.clone()), CellAddr::direct("PinX")), (SheetRef::Shape(at.clone()), CellAddr::direct("PinY"))])
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/page/drop_scale/tests.rs"]
mod tests;
