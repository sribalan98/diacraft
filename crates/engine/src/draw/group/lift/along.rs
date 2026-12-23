//! A one-dimensional shape that lies along the axes of its parent, carried through a turn (`docs/commands/shapes.md`).
//!
//! The box of such a shape is the differences of its ends: `Width` is `EndX-BeginX` and `Height` is `EndY-BeginY` (a dynamic connector, a line of the
//! notations), or a `User` cell reads the differences (a callout drawn from its ends). Its `Angle` is a number, as a rule 0, and the ends alone say
//! which way it runs. **So it keeps its `Angle`**: turned with the frame it leaves, its box would be laid from the pin the wrong way, and its path off
//! its ends.
//!
//! What a turn does change is what the shape holds as numbers in its own frame. For a shape sized by its ends the rows of a route, the connection
//! points, the handles and the label are carried, so that the picture on the page stays; what follows the size by a formula is left to it. A callout's
//! box stays level, as its words do, and only its leader follows.
//!
//! The frame is worked out again here, on the ends as they were carried, and not by the recalculation of the edit: the points need it now, and an end
//! glued to a shape that is still on its way would be worked out in the wrong frame.

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Evaluator, OperandMode, Value as Worked};
use diacraft_doc::{
    CachedUnit, Cell, CellAddr, CellEdit, CellWrite, Document, FormulaSlot, Owner, SectionKey, Shape, ShapeRef, SheetRef, Value, WriteOrigin,
};
use kurbo::Point;

use super::{Affine, has_formula};
use crate::draw::Problem;
use crate::draw::carried::{OldSection, Path, SAME, carried_sections, label_pins, read_path, transfer};
use crate::draw::connectors::write_section;
use crate::draw::label;
use crate::draw::read::{Pose, Reader};
use crate::draw::route::P;
use crate::stencil::number_text;

/// The cells of a shape along the axes that a turn of its parent's frame can change: a recalculation works them out with what reads them.
pub(super) const CHANGED: [&str; 11] = ["Width", "Height", "PinX", "PinY", "LocPinX", "LocPinY", "FlipX", "FlipY", "TxtPinX", "TxtPinY", "TxtAngle"];

/// The cells of the frame that read the ends, and then those that read the size: worked out in this order.
const FRAME: [&[&str]; 2] = [&["Width", "Height", "PinX", "PinY", "FlipX", "FlipY"], &["LocPinX", "LocPinY"]];

/// The most `User` rows of a shape looked at for one that reads the ends.
const MAX_USER_ROWS: usize = 64;

/// The steps of the evaluator's budget for the frames of one carry, for each shape.
const FRAME_STEPS: u64 = 2_000;

/// A shape sized by its ends as it was before they were carried.
pub(super) struct Along {
    page: u32,
    at: ShapeRef,
    /// The pose the shape would have if it turned with the frame it leaves: where what it draws is to stay.
    drawn: Pose,
    size: P,
    path: Vec<OldSection>,
    /// The places held as two numbers: the connection points and the handles.
    points: Vec<([CellAddr; 2], P)>,
    /// The middle of the label and its `TxtAngle`, the angle only when it is a number.
    label: Option<(P, Option<f64>)>,
}

/// Whether the shape lies along the axes of its parent: its size, or a `User` cell, is the difference of its ends along one of them.
pub(super) fn lies_along(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    sized_by_ends(reader, sheet) || {
        let rows = reader.resolver().effective_rows_within(sheet, &SectionKey::new("User", None), MAX_USER_ROWS);
        rows.and_then(Result::ok).is_some_and(|rows| {
            rows.iter()
                .any(|row| row.cells.iter().any(|(name, found)| name.as_str() == "Value" && found.formula.cell.is_some_and(is_run_along_an_axis)))
        })
    }
}

fn sized_by_ends(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    ["Width", "Height"].iter().any(|name| {
        let found = reader.resolver().resolve(sheet, &CellAddr::direct(name));
        found.and_then(|found| found.formula.cell).is_some_and(is_run_along_an_axis)
    })
}

/// Whether the formula of a cell reads the begin and the end along one axis and not along the other: the length of a line reads both.
fn is_run_along_an_axis(cell: &Cell) -> bool {
    let FormulaSlot::Local(formula) = &cell.formula else { return false };
    let Ok(spans) = diacraft_formula::reference_spans(&formula.source) else { return false };
    let reads = |name: &str| {
        spans.iter().any(|span| {
            let own = span.reference.qualifiers.is_empty();
            matches!(span.reference.path.as_slice(), [one] if own && one.name.eq_ignore_ascii_case(name))
        })
    };
    (reads("BeginX") && reads("EndX")) != (reads("BeginY") && reads("EndY"))
}

/// What is to be carried of the shape at `at`, with the pose `own`, when `by` takes it to another frame: `None` for a shape that holds nothing to carry (a
/// callout, whose leader follows its ends), and for one that is on no page. `budget` is how many rows of paths the call may still read; a path past it, or with a
/// row of a kind that is not carried, is left as its rows are.
pub(super) fn read(reader: &Reader<'_>, at: &ShapeRef, own: &Pose, by: &Affine, budget: &mut usize) -> Option<Along> {
    let sheet = SheetRef::Shape(at.clone());
    let Owner::Page(page) = at.owner else { return None };
    if !sized_by_ends(reader, &sheet) {
        return None;
    }
    let shape = reader.doc().shape(at)?;
    let (pin, angle, flip_x, flip_y) = by.lift(own);
    let path = match read_path(reader, at, budget) {
        Path::Sections(sections) => sections.into_iter().filter(|section| section.in_numbers).collect(),
        Path::Kept => Vec::new(),
    };
    let label = shape.text.is_some().then(|| {
        let turned = (!has_formula(reader, &sheet, "TxtAngle")).then(|| reader.number(&sheet, "TxtAngle"));
        ((reader.number(&sheet, "TxtPinX"), reader.number(&sheet, "TxtPinY")), turned)
    });
    Some(Along {
        page,
        at: at.clone(),
        drawn: Pose { pin, loc: own.loc, angle, flip_x, flip_y },
        size: (reader.number(&sheet, "Width"), reader.number(&sheet, "Height")),
        path,
        points: own_points(reader, &sheet, shape),
        label,
    })
}

/// The connection points and the handles of the shape's own that are held as two numbers.
fn own_points(reader: &Reader<'_>, sheet: &SheetRef, shape: &Shape) -> Vec<([CellAddr; 2], P)> {
    let is_number = |cell: &Cell| matches!(cell.formula, FormulaSlot::Absent) && cell.value.as_ref().and_then(Value::number).is_some();
    let mut points = Vec::new();
    for section in shape.sheet.sections.iter().filter(|s| !s.del && matches!(s.name.as_str(), "Connection" | "Control")) {
        for row in section.rows.iter().filter(|r| !r.del) {
            let Some(key) = row.key(section.name.as_str()) else { continue };
            if ["X", "Y"].iter().all(|name| row.cells.get(*name).is_some_and(is_number)) {
                let cells = ["X", "Y"].map(|name| CellAddr::in_row(section.name.as_str(), section.ix, key.clone(), name));
                let place = (reader.addr_number(sheet, &cells[0]), reader.addr_number(sheet, &cells[1]));
                points.push((cells, place));
            }
        }
    }
    points
}

/// Works the frames of the shapes out on the ends they now have, and carries to them what the shapes hold as numbers.
pub(super) fn carry(doc: &mut Document, shapes: &[Along]) -> Result<(), Problem> {
    for names in FRAME {
        let cells = shapes.iter().flat_map(|shape| names.iter().map(|name| (SheetRef::Shape(shape.at.clone()), CellAddr::direct(name)))).collect();
        work_out(doc, cells, shapes.len())?;
    }
    // The place of a label that follows the size is worked out too, so that it is not taken for one that a person moved.
    let pins = {
        let reader = Reader::new(doc);
        let labelled = shapes.iter().filter(|shape| shape.label.is_some()).map(|shape| SheetRef::Shape(shape.at.clone()));
        labelled
            .flat_map(|sheet| label::PINS.map(|(name, creation)| Some((sheet.clone(), label::pin_cell(&reader, &sheet, name, creation)?))))
            .flatten()
            .collect()
    };
    work_out(doc, pins, shapes.len())?;
    for shape in shapes {
        carry_one(doc, shape)?;
    }
    Ok(())
}

fn carry_one(doc: &mut Document, shape: &Along) -> Result<(), Problem> {
    let sheet = SheetRef::Shape(shape.at.clone());
    let (sections, numbers) = {
        let reader = Reader::new(doc);
        let now = reader.pose(&sheet);
        let map = transfer(&shape.drawn, &now);
        let sections = carried_sections(&shape.path, shape.size, map, reader.number(&sheet, "Width"), Some).unwrap_or_default();
        let mut numbers: Vec<(CellAddr, f64)> = Vec::new();
        for (cells, place) in &shape.points {
            let to = map * Point::new(place.0, place.1);
            let [x, y] = cells;
            numbers.extend(
                [(x, place.0, to.x), (y, place.1, to.y)].into_iter().filter(|(_, was, now)| (now - was).abs() > SAME).map(|(c, _, n)| (c.clone(), n)),
            );
        }
        if let Some((middle, turned)) = &shape.label {
            numbers.extend(label_pins(&reader, &sheet, map * Point::new(middle.0, middle.1)));
            // The text block lies at the shape's angle with `TxtAngle` added, or taken off under one flip.
            let lies = |pose: &Pose, turned: f64| if pose.flip_x != pose.flip_y { pose.angle - turned } else { pose.angle + turned };
            if let Some(was) = turned {
                let net = lies(&shape.drawn, *was);
                let want = label::wrapped(if now.flip_x != now.flip_y { now.angle - net } else { net - now.angle });
                if label::wrapped(want - was).abs() > SAME {
                    numbers.push((CellAddr::direct("TxtAngle"), want));
                }
            }
        }
        (sections, numbers)
    };
    for section in sections {
        write_section(doc, shape.page, &shape.at.path, section.ix, section.rows, &section.inherited)?;
    }
    let writes: Vec<(SheetRef, CellWrite)> = numbers
        .into_iter()
        .filter(|(_, number)| number.is_finite())
        .map(|(addr, number)| {
            let edit = CellEdit::Value(Value::from_text(&number_text(number)));
            (sheet.clone(), CellWrite { addr, edit, origin: WriteOrigin::Drawing })
        })
        .collect();
    if !writes.is_empty() {
        doc.write_batch(writes)?;
    }
    Ok(())
}

/// Gives those of `cells` that hold a formula the number it comes to on the values the document holds now, under the `Evaluation` origin, so the formula stays.
fn work_out(doc: &mut Document, cells: Vec<(SheetRef, CellAddr)>, shapes: usize) -> Result<(), Problem> {
    let options = EvalOptions { operands: OperandMode::Cached, ..crate::measure::eval_options() };
    let steps = FRAME_STEPS.saturating_mul(u64::try_from(shapes).unwrap_or(u64::MAX));
    let mut context = EvalCtx::new(options, Budget::with_steps(steps));
    let worked: Vec<(SheetRef, CellWrite)> = {
        let reader = Reader::new(doc);
        let mut evaluator = Evaluator::new(doc, &mut context);
        let mut number_of = |sheet: &SheetRef, addr: &CellAddr| {
            let found = reader.resolver().resolve(sheet, addr)?.formula.cell?;
            if !matches!(found.formula, FormulaSlot::Local(_)) {
                return None;
            }
            let number = match evaluator.evaluate(&CellAddress::new(sheet.clone(), addr.clone())) {
                Worked::Number(q) => q.stored,
                Worked::Bool(is_set) => f64::from(u8::from(is_set)),
                _ => return None,
            };
            (number.is_finite() && (number - reader.addr_number(sheet, addr)).abs() > SAME).then_some(number)
        };
        cells
            .into_iter()
            .filter_map(|(sheet, addr)| {
                let number = number_of(&sheet, &addr)?;
                let edit = CellEdit::Cached { value: Value::from_text(&number_text(number)), error: None, unit: CachedUnit::Keep };
                Some((sheet, CellWrite { addr, edit, origin: WriteOrigin::Evaluation }))
            })
            .collect()
    };
    if !worked.is_empty() {
        doc.write_batch(worked)?;
    }
    Ok(())
}
