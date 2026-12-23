//! What the sheets above a shape give it, asked of the drawing and of the file: a cell that the shape of the drawing leaves to its master or to its style sheets is another when the file stops the formula it
//! took from there, or gives the shape another sheet to take it from, though no cell of the drawing's shape is missing.

use std::collections::HashMap;

use diacraft_doc::{Cell, CellAddr, Resolved, Shape, ShapeRef, ShapeType, SheetRef, Source, Value};

use super::super::cells::{Same, class_of, drawn_default, is_default, is_drawn_default, is_theme_placeholder, kind_of, own_formula, same_formula};
use super::super::class::Class;
use super::super::meter::Stop;
use super::place::Place;
use super::{Compare, RESOLVE_STEPS, cut, effective, near_text, same_link};
use crate::draw::{rewrite_refs, sheet_refs};
use crate::odgfile::flatten::constant_colour;

/// The items a shape counts as in the budget, beside those it holds: itself, and the cells of its look and of its text block that it may leave to the sheets above it, two lookups each.
pub(super) const LOOK_ITEMS: usize = 8;

/// The cells that say whether a shape has a fill, a line and a shadow. Each of the other lists is asked for only where the one of these it belongs to shows something.
const SHOWN: [&str; 4] = ["FillPattern", "FillGradientEnabled", "LinePattern", "ShdwPattern"];

/// The cells of a fill that is not none.
const FILL: [&str; 2] = ["FillForegnd", "FillForegndTrans"];

/// The cells of the ground of a pattern, which a solid fill does not show.
const GROUND: [&str; 2] = ["FillBkgnd", "FillBkgndTrans"];

/// The cells of a line that is not none.
const LINE: [&str; 7] = ["LineWeight", "LineColor", "LineColorTrans", "LineCap", "Rounding", "BeginArrow", "EndArrow"];

/// The ends of a line, each with the cell of its size, which shows where the end does.
const ENDS: [(&str, &str); 2] = [("BeginArrow", "BeginArrowSize"), ("EndArrow", "EndArrowSize")];

/// The cells of a shadow that is not none.
const SHADOW: [&str; 5] = ["ShdwForegnd", "ShdwForegndTrans", "ShapeShdwType", "ShapeShdwOffsetX", "ShapeShdwOffsetY"];

/// The cells that place the words of a shape in it.
const WORDS: [&str; 5] = ["VerticalAlign", "TopMargin", "BottomMargin", "LeftMargin", "RightMargin"];

impl Compare<'_> {
    /// **A formula that its master gives a cell of a shape** and that the shape holds none of itself, against the one the cell has in the file (**only for an `.odg`**, whose writer states what a shape
    /// takes from its master for the programs that read no master): a file that holds the value alone draws the same shape, which no longer follows its theme, its data, its size or its group. The formula
    /// of the file is the shape's own or its master's, the master's shapes by the numbers of the page's. A formula that is a number or a colour of fixed numbers says no more than the value, and that of the point an end is glued to is the glue's.
    pub(super) fn formula_of_the_master(&mut self, place: &Place<'_>) -> Result<(), Stop> {
        // The pin of a group is worked out from the box of its members in a save into the file, as it is where the drawing's group holds the formula itself.
        let of_the_box = self.group_here && matches!(place.name, "LocPinX" | "LocPinY");
        if place.section.is_some() || of_the_box || !self.reads_odg() {
            return Ok(());
        }
        self.step(RESOLVE_STEPS)?;
        let addr = CellAddr::direct(place.name);
        let Some(given) = self.resolver_before().resolve(&place.sheets.0, &addr).filter(|given| matches!(given.formula.source, Source::Master(_)))
        else {
            return Ok(());
        };
        let glued = self.glued_end(place);
        let says_more = |formula: &&str| formula.trim().parse::<f64>().is_err() && !glued.is_some_and(|end| end.makes(formula));
        let Some(wanted) = given.formula.cell.and_then(own_formula).filter(says_more) else { return Ok(()) };
        self.step(RESOLVE_STEPS.saturating_add(wanted.len() >> 6))?;
        let answer = self.resolver_after().resolve(&place.sheets.1, &addr);
        // (A formula of the shape itself names the shapes of the page, and one that the file's master gives names the master's, as the drawing's does.)
        let of_the_shape = answer.as_ref().is_some_and(|answer| answer.formula.source == Source::Local);
        let found = answer.and_then(|answer| answer.formula.cell).and_then(own_formula);
        let same = match found {
            Some(found) if of_the_shape && !sheet_refs(wanted).is_empty() => self.named_by_the_page(&given, wanted, found),
            Some(found) => same_formula(wanted, found) != Same::No || near_text(wanted, found),
            None => is_a_fixed_colour(&given),
        };
        if same {
            return Ok(());
        }
        self.count(Class::Formulas, 1, || {
            format!("the formula the master gives {} is not the file's: {} is {:?}", cut(place.name), cut(wanted), found.map(cut))
        });
        Ok(())
    }

    /// Whether `found` is the formula `wanted` of the master with each of the master's shapes by the number of the shape of the page that stands for it.
    fn named_by_the_page(&self, given: &Resolved<'_>, wanted: &str, found: &str) -> bool {
        let Some(rebind) = &given.rebind else { return false };
        let resolver = self.resolver_before();
        let mut names: HashMap<u32, u32> = HashMap::new();
        for (_, _, id) in sheet_refs(wanted) {
            let Some(shape) = resolver.rebind(rebind, id).and_then(|at| resolver.shape(&at)) else { return false };
            names.insert(id, shape.id);
        }
        rewrite_refs(wanted, &names).is_some_and(|named| same_formula(&named, found) != Same::No || near_text(&named, found))
    }

    /// **The look and the words that a shape of the page takes from the sheets above it, where the file gives it other sheets** (it is another's instance, or follows other style sheets): what neither shape
    /// holds in a cell of its own is asked for by what it resolves to. A cell that shows nothing is not asked for: the look of a shape with no outline, a colour of no fill, the ground of a solid one. → the
    /// classes (bits) of what differs.
    pub(super) fn given_by_other_sheets(&mut self, before: &Shape, after: &Shape, at: &(ShapeRef, ShapeRef)) -> Result<u32, Stop> {
        let (links, others) = (&before.sheet.links, &after.sheet.links);
        let same_links = same_link(links.line, others.line) && same_link(links.fill, others.fill) && same_link(links.text, others.text);
        let same_sheets = same_links && before.master == after.master && before.master_shape == after.master_shape;
        if !self.reads_odg() || before.kind == ShapeType::Guide || same_sheets {
            return Ok(0);
        }
        let mut flags = 0;
        let sheets = (SheetRef::Shape(at.0.clone()), SheetRef::Shape(at.1.clone()));
        self.step(RESOLVE_STEPS)?;
        if self.resolver_before().effective_sections(&sheets.0, "Geometry").is_some_and(|sections| !sections.is_empty()) {
            flags |= self.given_cells(&sheets, (before, after), &SHOWN)?;
            let shown = |name: &str| {
                let value = effective(self.resolver_before(), &sheets.0, &CellAddr::direct(name)).value;
                value.map(Value::from_text).and_then(|value| value.number()).unwrap_or(0.0)
            };
            let (pattern, line, shadow) = (shown("FillPattern"), shown("LinePattern"), shown("ShdwPattern"));
            let mut names: Vec<&str> = Vec::new();
            if pattern != 0.0 {
                names.extend(FILL);
            }
            if pattern > 1.0 {
                names.extend(GROUND);
            }
            if line != 0.0 {
                names.extend(LINE);
                names.extend(ENDS.iter().filter(|(end, _)| shown(end) != 0.0).map(|(_, size)| *size));
            }
            if shadow != 0.0 {
                names.extend(SHADOW);
            }
            flags |= self.given_cells(&sheets, (before, after), &names)?;
        }
        if before.text.is_some() || after.text.is_some() {
            flags |= self.given_cells(&sheets, (before, after), &WORDS)?;
        }
        Ok(flags)
    }

    /// What the cells `names` that neither shape holds itself resolve to in the drawing and in the file. → the classes (bits) of those that differ.
    fn given_cells(&mut self, sheets: &(SheetRef, SheetRef), (before, after): (&Shape, &Shape), names: &[&str]) -> Result<u32, Stop> {
        let mut flags = 0;
        for name in names {
            if before.sheet.cells.contains_key(*name) || after.sheet.cells.contains_key(*name) {
                continue;
            }
            self.step(RESOLVE_STEPS.saturating_mul(2))?;
            let addr = CellAddr::direct(name);
            let wanted = effective(self.resolver_before(), &sheets.0, &addr).value;
            let found = effective(self.resolver_after(), &sheets.1, &addr).value;
            let kind = kind_of(None, name, &Cell::default());
            // What a cell that nothing gives is drawn with, and the placeholder of a cell of the theme, which is no value to differ from.
            let nothing = |text: &str| {
                let drawn = if drawn_default(None, name).is_some() { is_drawn_default(None, name, text) } else { is_default(kind, text) };
                drawn || is_theme_placeholder(kind, text)
            };
            let same = match (wanted, found) {
                (Some(wanted), Some(found)) => self.same(kind, wanted, found)? != Same::No,
                (Some(one), None) | (None, Some(one)) => nothing(one),
                (None, None) => true,
            };
            if !same {
                flags |= self.flag(class_of(None, name), || {
                    format!("the sheets above the shape give {name} = {:?}, and the file's give {:?}", wanted.map(cut), found.map(cut))
                });
            }
        }
        Ok(flags)
    }
}

/// Whether the cell `name` of a shape is judged by what shows of it, where the file gives the shape other sheets ([`Compare::given_by_other_sheets`]).
pub(super) fn is_judged_by_what_shows(name: &str) -> bool {
    [&SHOWN[..], &FILL, &GROUND, &LINE, &SHADOW, &WORDS].iter().any(|names| names.contains(&name)) || ENDS.iter().any(|(_, size)| *size == name)
}

/// Whether the formula is the colour of fixed numbers that the cell shows (`RGB(51,102,153)`): the value says it whole.
fn is_a_fixed_colour(given: &Resolved<'_>) -> bool {
    let Some(formula) = given.formula.cell.map(|cell| cell.formula.clone()) else { return false };
    let value = given.value.cell.and_then(|cell| cell.value.clone());
    constant_colour(&Cell { formula, value, ..Cell::default() }).is_some()
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/check/compare/given/tests.rs"]
mod tests;
