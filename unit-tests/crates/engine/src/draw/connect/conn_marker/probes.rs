//! Readers of a connection mark for the tests.

use diacraft_calc::row_refs::RowName;

use super::Marker;

impl Marker {
    /// The generation of the point on `row`: 0 for an original (a row no term names). **A name is told by the spelling the term has it in**, which is the spelling the section
    /// gives the row ([`super::parse`] writes it so, whatever case a text spelled it in), and not in any case: a row whose name differs from another's only in case is another row
    /// (the exact spelling names the row first), so `ROW_5` is not the point a term of `Row_5` stands for. A reference with no row is row 1.
    pub fn generation_of(&self, row: &RowName) -> u8 {
        let wanted = if *row == RowName::Default { &RowName::Number(1) } else { row };
        self.terms.iter().find(|t| t.row == *wanted).map_or(0, |t| t.generation)
    }
}
