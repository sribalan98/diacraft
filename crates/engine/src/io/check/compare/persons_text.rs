//! A person's words that come back as another spelling of one number: a code "007" that the file gives as 7.
//!
//! Two texts of one number are one value for a cell that holds a number (`cells::same_value`). A value of a custom property or a user-defined cell is what a person typed, so there the
//! characters are the value: the case `docs/diacraft-format.md` names for the VSDX check.

use diacraft_doc::alt_text::STRING_UNIT;
use diacraft_doc::{Cell, CellAddr};

use super::super::cells::{Same, own_formula};
use super::super::meter::Stop;
use super::place::Place;
use super::{Compare, RESOLVE_STEPS, effective};

/// The sections whose `Value` cells hold what a person typed.
const TYPED_SECTIONS: [&str; 2] = ["Property", "User"];

/// The values of `Prop.*.Type` that hold words: a string, and a choice from a fixed or an open list (`sections-shape-data.md`). The others hold a number, a truth, a date or money.
const WORD_TYPES: [&str; 3] = ["0", "1", "4"];

impl Compare<'_> {
    /// [`Compare::persons_text`] for a cell the file holds and the drawing takes from the sheets above.
    pub(super) fn persons_text_added(&mut self, verdict: Same, place: &Place<'_>, read: &Cell) -> Result<Same, Stop> {
        if verdict != Same::InAnotherForm {
            return Ok(verdict);
        }
        match self
            .resolver_before()
            .resolve(&place.sheets.0, &CellAddr::at(place.section, place.row, place.name))
            .and_then(|resolved| resolved.value.cell)
        {
            Some(drawn) => self.persons_text(verdict, place, drawn, Some(read)),
            None => Ok(verdict),
        }
    }

    /// `verdict` as it is, but [`Same::No`] where the two cells are two spellings of one number that a person reads apart. `drawn` is the cell the drawing holds or is given, `read` the
    /// cell of the file, `None` where the sheets above give the file's value.
    pub(super) fn persons_text(&mut self, verdict: Same, place: &Place<'_>, drawn: &Cell, read: Option<&Cell>) -> Result<Same, Stop> {
        if verdict != Same::InAnotherForm {
            return Ok(verdict);
        }
        let section = place.section.map(|(name, _)| name);
        let typed_place = place.name == "Value" && section.is_some_and(|name| TYPED_SECTIONS.contains(&name));
        let unit_of_drawn = drawn.unit.as_deref();
        let unit_of_read = read.and_then(|cell| cell.unit.as_deref());
        let string = [unit_of_drawn, unit_of_read].contains(&Some(STRING_UNIT));
        // A unit that is not the string's says the value is a number, a truth or a date.
        if !string && (!typed_place || unit_of_drawn.or(unit_of_read).is_some()) {
            return Ok(verdict);
        }
        // What a formula works out to is no text a person typed, but for a text written as one.
        if own_formula(drawn).is_some_and(|formula| !is_quoted(formula)) && !string {
            return Ok(verdict);
        }
        let Some(wanted) = drawn.value.as_ref().map(|value| value.text()) else { return Ok(verdict) };
        let found = match read.and_then(|cell| cell.value.as_ref()) {
            Some(value) => value.text(),
            None => {
                self.step(RESOLVE_STEPS)?;
                match effective(self.resolver_after(), &place.sheets.1, &CellAddr::at(place.section, place.row, place.name)).value {
                    Some(value) => value,
                    None => return Ok(verdict),
                }
            }
        };
        if wanted.trim() == found.trim() {
            return Ok(verdict);
        }
        if string || is_code(wanted) || is_code(found) {
            return Ok(Same::No);
        }
        // A custom property of words: its type says so, and a property with no type is a string.
        let (Some(("Property", ix)), Some(row)) = (place.section, place.row) else { return Ok(verdict) };
        self.step(RESOLVE_STEPS)?;
        let given = effective(self.resolver_before(), &place.sheets.0, &CellAddr::in_row("Property", ix, row.clone(), "Type"));
        let words = given.value.is_none_or(|value| WORD_TYPES.contains(&value.trim()));
        Ok(if words { Same::No } else { verdict })
    }
}

/// Whether a formula is one quoted text.
fn is_quoted(formula: &str) -> bool {
    let formula = formula.trim().trim_start_matches('=').trim();
    formula.len() >= 2 && formula.starts_with('"') && formula.ends_with('"')
}

/// Whether a text is a number written as a code: it starts with a zero and another digit.
fn is_code(text: &str) -> bool {
    let mut characters = text.trim().chars();
    characters.next() == Some('0') && characters.next().is_some_and(|c| c.is_ascii_digit())
}
