//! What a copy takes besides its fill and line: the look of its text block, and the line ends of a shape that is not 1-D.

mod rest_of_styles;

use diacraft_doc::{Cell, CellAddr, CellName, Shape, Sheet, SheetRef, Source, Value};

use super::{ARROW_CELLS, Flattener, MARGINS, Work};
use crate::formatting::LookVal;

/// The most two places of an outline are apart along an axis and still one, in inches.
const SAME_POINT: f64 = 1e-6;

impl Flattener<'_, '_, '_> {
    /// The vertical alignment and the margins of the copy, each a constant of what the shape resolves to, left out when the copy keeps its links (`carried`) and the style is where
    /// the cell is found ([`Self::own`]). **A 1-D shape is given them only where itself or a style sheet states one** ([`Self::states`]).
    pub(super) fn text_block_style(
        &self,
        at: &SheetRef,
        carried: Option<u32>,
        one_d: bool,
        sheet: &mut Sheet,
        work: &mut Work,
    ) -> Result<(), String> {
        if self.states(at, one_d, "VerticalAlign")
            && self.own(at, carried, "VerticalAlign", work)?
            && let Some(cell) = self.number(at, "VerticalAlign", work)?
        {
            sheet.set_cell(&CellAddr::direct("VerticalAlign"), cell).map_err(|why| why.to_string())?;
        }
        // The four margins are written together: the shape has them from the style alone, or it holds one of them (or its master does) and all four are written.
        let mut any = false;
        for name in MARGINS {
            let number = matches!(self.look.val(at, &CellAddr::direct(name)), LookVal::Num(_));
            if number && self.states(at, one_d, name) && self.own(at, carried, name, work)? {
                any = true;
            }
        }
        if any {
            for name in MARGINS {
                let cell = self.number(at, name, work)?.unwrap_or_else(|| Cell::constant(Value::from_text("0")).with_unit("IN"));
                sheet.set_cell(&CellAddr::direct(name), cell).map_err(|why| why.to_string())?;
            }
        }
        Ok(())
    }

    /// **The line ends of a shape that is not 1-D and has an outline** (`sheet`, the copy, holds a `Geometry` section; an open run draws the ends): each end that is not none, with
    /// its size, as the shape holds it, or as a constant of what a style sheet gives it, for the copy has no link to the sheet. What its master holds comes by the link, as does what a
    /// style gives a copy that keeps its links (`carried`). An end of none is held where the shape says it over another ([`Self::none_over_an_end`]), and the size a shape with an open
    /// outline holds for an end of none is held too. An end of a shape with no outline draws nothing and is left out, which the check after the save says.
    pub(super) fn outline_line_ends(
        &self,
        at: &SheetRef,
        shape: &Shape,
        carried: Option<u32>,
        sheet: &mut Sheet,
        work: &mut Work,
    ) -> Result<(), String> {
        if !sheet.sections.iter().any(|section| section.name.as_str() == "Geometry") {
            return Ok(());
        }
        for (arrow, size) in ARROW_CELLS {
            if self.look.num(at, &CellAddr::direct(arrow), 0.0) == 0.0 {
                if self.none_over_an_end(at, shape, arrow, work)? {
                    hold_own(shape, arrow, sheet)?;
                }
                if shape.sheet.cells.contains_key(size) && has_an_open_run(sheet, work)? {
                    hold_own(shape, size, sheet)?;
                }
                continue;
            }
            for name in [arrow, size] {
                let cell = if let Some(own) = shape.sheet.cells.get(name) {
                    Some(own.clone())
                } else if carried.is_none() && !self.through_link(at, shape, name) && self.of_a_sheet(at, name) {
                    self.number(at, name, work)?.map(|cell| if name == arrow { self.with_use(at, name, cell) } else { cell })
                } else {
                    None
                };
                if let Some(cell) = cell {
                    sheet.set_cell(&CellAddr::direct(name), cell).map_err(|why| why.to_string())?;
                }
            }
        }
        Ok(())
    }

    /// The second color of the figure of a group, and how far it is seen through, for a pattern that is drawn in two colors: the figure has no link that gives them.
    pub(super) fn second_color(&self, at: &SheetRef, sheet: &mut Sheet, work: &mut Work) -> Result<(), String> {
        let pattern = sheet.cells.get("FillPattern").and_then(|cell| cell.value.as_ref()).and_then(Value::number);
        if pattern.is_none_or(|pattern| pattern == 0.0 || pattern == 1.0) {
            return Ok(());
        }
        for (name, cell) in [("FillBkgnd", self.colour(at, "FillBkgnd", work)?), ("FillBkgndTrans", self.number(at, "FillBkgndTrans", work)?)] {
            if let Some(cell) = cell {
                sheet.cells.insert(CellName::new(name), cell);
            }
        }
        Ok(())
    }

    /// Whether the cell is stated for the copy: a shape that is not 1-D takes the root style's too, a 1-D one only what itself or a style sheet other than the root holds.
    fn states(&self, at: &SheetRef, one_d: bool, name: &str) -> bool {
        !one_d
            || self.of_a_sheet(at, name)
            || self.look.res.resolve(at, &CellAddr::direct(name)).is_some_and(|found| matches!(found.value.source, Source::Local))
    }

    /// Whether the cell is found in a style sheet other than the root, which the copy does not link.
    fn of_a_sheet(&self, at: &SheetRef, name: &str) -> bool {
        let found = self.look.res.resolve(at, &CellAddr::direct(name));
        found.is_some_and(|found| matches!(found.value.source, Source::Style { id, .. } if id != 0))
    }
}

/// Puts the cell `name` that `shape` holds itself into `sheet`, as it is.
fn hold_own(shape: &Shape, name: &str, sheet: &mut Sheet) -> Result<(), String> {
    let Some(own) = shape.sheet.cells.get(name) else { return Ok(()) };
    sheet.set_cell(&CellAddr::direct(name), own.clone()).map(drop).map_err(|why| why.to_string())
}

/// Whether an outline of `sheet` has a run that does not come back to where it began, by the values of its rows: such a run has two ends.
fn has_an_open_run(sheet: &Sheet, work: &mut Work) -> Result<bool, String> {
    let apart = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() > SAME_POINT || (a.1 - b.1).abs() > SAME_POINT;
    for section in sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry" && !section.del) {
        // Where the run in hand began, and where it is.
        let mut run: Option<((f64, f64), (f64, f64))> = None;
        for row in section.rows.iter().filter(|row| !row.del) {
            work.tick(1)?;
            let number = |name: &str| row.cells.get(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number);
            let (Some(kind), Some(x), Some(y)) = (row.row_type.as_deref(), number("X"), number("Y")) else { continue };
            match kind {
                "MoveTo" | "RelMoveTo" => {
                    if run.is_some_and(|(from, to)| apart(from, to)) {
                        return Ok(true);
                    }
                    run = Some(((x, y), (x, y)));
                }
                "Ellipse" | "InfiniteLine" => {}
                _ => run = Some((run.map_or((x, y), |(from, _)| from), (x, y))),
            }
        }
        if run.is_some_and(|(from, to)| apart(from, to)) {
            return Ok(true);
        }
    }
    Ok(false)
}
