//! **The rest of the look a style sheet gives a shape** ([`Flattener::rest_of_styles`]): each cell of the fill, the line and the text that the style sheets of the shape say otherwise than the root,
//! which no other rule of the copy holds. The copy has no link to the style sheet, so a cell nobody copies is the root's when the file is opened again: the second color of a pattern is black, a group
//! is drawn with the root's fill and line, and a text typed later has no color behind it.

use diacraft_doc::{CellAddr, CellName, Family, Shape, ShapeRef, Sheet, SheetRef, Text, ValueKind, cell_info};

use super::super::super::{Lost, STYLE_LOOK, TEXT_FORMAT, Work};
use super::super::text_of_styles::Given;
use super::super::{ARROW_CELLS, Flattener};
use crate::io::check::cells::is_default;

/// The families of cells that a style sheet gives a shape, each by a link of its own.
const FAMILIES: [Family; 3] = [Family::Fill, Family::Line, Family::Text];

impl Flattener<'_, '_, '_> {
    /// What the style sheets of the shape at `at` give its copy, which shows `text`: the rows that format the text ([`Flattener::text_of_styles`]) and the rest ([`Flattener::rest_of_styles`]). A copy
    /// that keeps its links (`carried`) has it all by them. → What of it comes to no value.
    pub(in super::super) fn look_of_styles(
        &self,
        at: &ShapeRef,
        carried: Option<u32>,
        text: Option<&Text>,
        sheet: &mut Sheet,
        work: &mut Work,
    ) -> Result<Lost, String> {
        if carried.is_some() {
            return Ok(0);
        }
        let left = self.text_of_styles(&SheetRef::Shape(at.clone()), text, sheet, work)?;
        Ok(self.rest_of_styles(at, false, sheet, work)? | if left { TEXT_FORMAT } else { 0 })
    }

    /// Puts into `sheet`, the copy's, each cell and each gradient stop that a style sheet other than the root gives the shape at `at` and that `sheet` does not hold, with the value that holds for the
    /// shape. What the shape's master holds is left to the link to it, and what the root says too is left to the root. **The ends of a line are left out for a shape that is no group (`group`)**: the
    /// copy has those that its outline draws. A shape that stands on the root alone costs three looks. → What of it comes to no value, which is told.
    fn rest_of_styles(&self, at: &ShapeRef, group: bool, sheet: &mut Sheet, work: &mut Work) -> Result<Lost, String> {
        let on = SheetRef::Shape(at.clone());
        let mut lost = 0;
        for family in FAMILIES {
            let Some(style) = self.style_of(at, family) else { continue };
            let names = work.names_of_styles(&self.look.res, &on, (family, style))?;
            for name in &names.cells {
                if sheet.cells.contains_key(name) || !group && ARROW_CELLS.iter().any(|(arrow, size)| [*arrow, *size].contains(&name.as_str())) {
                    continue;
                }
                match self.of_a_style(&on, &CellAddr::direct(name.as_str()), work)? {
                    Given::Cell(cell) => {
                        let kind = cell_info(None, name.as_str()).kind;
                        // A color is the one it shows: a number names one of the drawing's colors.
                        let shown = if kind == ValueKind::Color && family != Family::Text { self.colour(&on, name.as_str(), work)? } else { None };
                        let cell = shown.unwrap_or(cell);
                        // What a fill or a line is with no such cell is left out, where the root would not answer in its place.
                        let says_nothing = family != Family::Text
                            && cell.formula.text().is_none()
                            && cell.value.as_ref().is_some_and(|value| is_default(kind, value.text()))
                            && !self.root_holds(name.as_str());
                        if !says_nothing {
                            sheet.cells.insert(name.clone(), cell);
                        }
                    }
                    Given::NoValue => lost |= if family == Family::Text { TEXT_FORMAT } else { STYLE_LOOK },
                    Given::Nothing => {}
                }
            }
            // The stops of a gradient that nothing turns on draw nothing. A family has one gradient.
            let Some((section, _)) = names.stops.first() else { continue };
            let turned_on = if *section == "FillGradient" { "FillGradientEnabled" } else { "LineGradientEnabled" };
            if self.num(&on, turned_on, work)? != 0.0 && self.rows_of_styles(&on, section, names.stops.iter().map(|(_, ix)| *ix), sheet, work)? {
                lost |= STYLE_LOOK;
            }
        }
        Ok(lost)
    }

    /// [`Flattener::rest_of_styles`] for `sheet`, the own sheet of the copy of the group `shape` at `at`: a `draw:g` has no look of its own in the markup, so the whole of it is DiaCraft's data. **The rows
    /// that format the words are the group's own too**: the writer says of the element that shows the words that the group holds the rows it holds itself and no more. → What the group loses.
    pub(in super::super) fn look_of_a_group(&self, shape: &Shape, at: &ShapeRef, sheet: &mut Sheet, work: &mut Work) -> Result<Lost, String> {
        let lost = self.rest_of_styles(at, true, sheet, work)?;
        if self.style_of(at, Family::Text).is_none() {
            return Ok(lost);
        }
        let shown = self.words(shape, at, &mut Sheet::default(), work)?;
        let left = self.text_of_styles(&SheetRef::Shape(at.clone()), shown.as_ref().map(|(text, _)| &**text), sheet, work)?;
        Ok(lost | if left { TEXT_FORMAT } else { 0 })
    }

    /// The style sheet other than the root that the shape at `at` stands on for the cells of `family`, by its own link or, where it has none, by its master's shape's.
    pub(in super::super) fn style_of(&self, at: &ShapeRef, family: Family) -> Option<u32> {
        let res = &self.look.res;
        let of_the_master =
            || res.master_step(at).ok().flatten().and_then(|step| res.shape(&step.shape)).and_then(|shape| shape.sheet.links.get(family));
        res.shape(at).and_then(|shape| shape.sheet.links.get(family).or_else(of_the_master)).filter(|style| *style != 0)
    }

    /// Whether the root style holds the cell `name` itself.
    fn root_holds(&self, name: &str) -> bool {
        self.look.res.sheet(&SheetRef::Style(0)).is_some_and(|root| root.cells.contains_key(&CellName::new(name)))
    }
}
