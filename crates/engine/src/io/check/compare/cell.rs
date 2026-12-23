//! The phases of a cell's comparison.

use diacraft_doc::{Cell, CellAddr, FormulaSlot};

use super::super::cells::{Same, class_of, is_default, is_drawn_default, kind_of, own_formula, same_formula};
use super::super::class::Class;
use super::super::meter::Stop;
use super::glue::GluedEnd;
use super::place::Place;
use super::{Compare, RESOLVE_STEPS, cut, effective, is_the_colour_held, near_text, numbers_in};

impl Compare<'_> {
    /// **A glued end's formula is the glue's**: the reader of each format makes `BeginX`, `BeginY`, `EndX` and `EndY` of a glued end from the glue (`PAR(PNT(..))`), so
    /// they are no formulas of the person's, and a file that keeps the glue gives them back in its reader's form. The connection is judged as one ([`Compare::connections`], in its
    /// class), and its cells' formulas are not counted again. **In an `.odg` that is so for the glue's own formulas alone** ([`GluedEnd::makes`](super::glue::GluedEnd::makes)): one of the pin of the shape is the drawing's.
    pub(super) fn compare_formulas(&mut self, place: &Place<'_>, before: &Cell, after: Option<&Cell>, differs: bool) -> Result<(), Stop> {
        let glued = self.glued_end(place);
        let by_glue = |formula: &str| glued.is_some_and(|end| end.makes(formula));
        if before.formula == FormulaSlot::Inherit {
            return self.formula_of_the_master(place);
        }
        if let Some(wanted) = own_formula(before).filter(|wanted| !by_glue(wanted)) {
            let local = after.and_then(own_formula);
            let verdict = match local {
                Some(found) if self.reads_odg() && same_formula(wanted, found) == Same::No && near_text(wanted, found) => Same::InAnotherForm,
                Some(found) => same_formula(wanted, found),
                None => {
                    self.step(RESOLVE_STEPS)?;
                    let given = effective(self.resolver_after(), &place.sheets.1, &CellAddr::at(place.section, place.row, place.name));
                    match given.formula {
                        Some(found) => same_formula(wanted, found),
                        // A cell the file does not hold reads its default formula: the drawing's that is that formula comes back as it.
                        None if after.is_none() && self.reads_default_formula(place, before) => Same::InAnotherForm,
                        // A formula that is a colour of fixed numbers and no more, whose colour the file holds, is no loss in an `.odg`, on a splice and on a save from the model alike.
                        None if self.reads_odg() && is_the_colour_held(place, before, given.value) => Same::Exactly,
                        None => Same::No,
                    }
                }
            };
            match verdict {
                Same::Exactly => {}
                Same::InAnotherForm => self.tally.as_values = true,
                // The outline and the connection points of a turned or flipped shape are written as the values their formulas work out to: when the values come back, nothing is lost (an `.odg`).
                Same::No
                    if !differs
                        && ((self.pose_here && matches!(place.section.map(|(name, _)| name), Some("Geometry" | "Connection")))
                            || (self.group_here && place.section.is_none() && matches!(place.name, "LocPinX" | "LocPinY"))) => {}
                Same::No => {
                    self.count(Class::Formulas, 1, || {
                        format!("the formula of {:?}.{} is lost: {}", place.section.map(|(name, _)| cut(name)), cut(place.name), cut(wanted))
                    });
                }
            }
        }
        Ok(())
    }

    /// The glued end that the cell at `place` is of.
    pub(super) fn glued_end(&self, place: &Place<'_>) -> Option<GluedEnd> {
        let [begin, end] = self.glued_here;
        match (place.section, place.name) {
            (None, "BeginX" | "BeginY") => begin,
            (None, "EndX" | "EndY") => end,
            _ => None,
        }
    }

    /// A cell the file holds and the drawing holds none of: the value the drawing gives it where it is (the sheets above it) against the file's, and the formula a master gives it
    /// ([`Compare::formula_of_the_master`]). Only what is not the same counts.
    pub(super) fn cell_added(&mut self, place: &Place<'_>, after: &Cell) -> Result<Option<Class>, Stop> {
        self.step(1)?;
        // A cell of the reader's or the writer's own making, which no drawing states.
        if after.value.as_ref().is_some_and(|found| self.made_by_the_file(place, found.text())) {
            return Ok(None);
        }
        self.formula_of_the_master(place)?;
        let Some(found) = after.value.as_ref() else { return Ok(None) };
        let kind = kind_of(place.section.map(|(name, _)| name), place.name, after);
        self.step(RESOLVE_STEPS)?;
        let given = effective(self.resolver_before(), &place.sheets.0, &CellAddr::at(place.section, place.row, place.name));
        let verdict = match given.value {
            Some(wanted) => self.same(kind, wanted, found.text())?,
            // **The drawing held nothing for the cell**, not even from a style sheet or its master: it was drawn with what nothing gives a cell of
            // its kind (the number 0, black, nothing), and a file that writes that is the same; **one that writes anything else draws the shape
            // otherwise, and is a difference** (the comparison goes both ways: a gradient's angle that a reader adds is named).
            None if is_default(kind, found.text()) => Same::Exactly,
            // What the shape is drawn with when nothing gives the cell (a line end's size, 2), written on it.
            None if is_drawn_default(place.section.map(|(name, _)| name), place.name, found.text()) => Same::InAnotherForm,
            // What a writer states for the root of a drawing of DiaCraft's own where nothing says, which it hands back without.
            None if self.states_the_root(place, found.text()) => Same::Exactly,
            None => Same::No,
        };
        let verdict = self.persons_text_added(verdict, place, after)?;
        Ok(match verdict {
            // A value the sheets above gave the shape in the drawing, written on the shape in the file, is a value the file holds.
            Same::Exactly => {
                self.tally.as_values |= given.value.is_some();
                None
            }
            Same::InAnotherForm => {
                self.tally.as_values = true;
                None
            }
            Same::No => {
                let class = class_of(place.section.map(|(name, _)| name), place.name);
                self.say(class, || {
                    format!(
                        "the file adds {:?}.{} = {:?}, which the drawing gives as {:?}",
                        place.section.map(|(name, _)| cut(name)),
                        cut(place.name),
                        cut(found.text()),
                        given.value.map(cut)
                    )
                });
                Some(class)
            }
        })
    }

    /// A unit the file states the length in another way is the same value in another form.
    pub(super) fn unit_in_another_form(&mut self, before: &Cell, after: Option<&Cell>) {
        if let (Some(unit), Some(found)) = (before.unit.as_deref(), after.and_then(|c| c.unit.as_deref()))
            && !unit.eq_ignore_ascii_case(found)
        {
            self.tally.as_values = true;
        }
    }

    /// What the cell holds that no field reads (an attribute of its own, a node inside it) is kept data.
    pub(super) fn kept_cell_data(&mut self, place: &Place<'_>, before: &Cell, after: Option<&Cell>) {
        if let Some(found) = after
            && (!self.attrs_kept(&before.raw, &found.raw))
        {
            self.count(Class::KeptData, 1, || {
                format!("the attributes of the cell {:?}.{}", place.section.map(|(name, _)| cut(name)), cut(place.name))
            });
        }
    }
}

/// **The last knot of a cubic with no inner knot is a scale**: a `NURBSTo` of degree 3 whose listed knots are 0 draws the one Bezier curve of its points whatever its last
/// knot is, and an `.odg` gives back 1 where the router wrote the length it measured.
pub(super) fn same_single_cubic(wanted: &str, found: &str) -> bool {
    let (Some((a, xs)), Some((b, ys))) = (numbers_in(wanted), numbers_in(found)) else { return false };
    // The last knot, the degree, the two types, then each of the two points listed with its knot and weight.
    let single = |numbers: &[f64]| matches!(numbers, [last, 3.0, _, _, _, _, 0.0, _, _, _, 0.0, _] if *last > 0.0);
    a == b && a.starts_with("NURBS(") && single(&xs) && single(&ys) && xs.iter().zip(&ys).skip(1).all(|(x, y)| (x - y).abs() <= 4e-4)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/check/compare/cell/tests.rs"]
mod tests;
