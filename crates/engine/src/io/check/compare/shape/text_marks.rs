//! **The rows that the marks of a text name** ([`Compare::marks_of_no_row`]): a run whose row is not there is drawn by the row of the style sheet, whatever the rows of the shape say.

use std::collections::BTreeSet;

use diacraft_doc::{RowKey, Shape, ShapeRef, TextPart};

use super::super::super::class::Class;
use super::super::super::meter::Stop;
use super::super::{Compare, RESOLVE_STEPS};

/// A row that a mark names: its section and its number.
type Marked = (&'static str, u32);

impl Compare<'_> {
    /// Counts the marks of the text of `after`, the shape of the file at `after_at`, that name a row neither it nor its master's shape holds, where the text of the drawing has no such mark. Row 0 is none:
    /// a style sheet answers for it. → The class, when there is one.
    pub(super) fn marks_of_no_row(&mut self, before: &Shape, after: &Shape, after_at: &ShapeRef) -> Result<u32, Stop> {
        self.step(after.text.as_ref().map_or(0, |text| text.parts.len()))?;
        let named = marked(after);
        if named.is_empty() {
            return Ok(0);
        }
        self.step(RESOLVE_STEPS.saturating_add(before.text.as_ref().map_or(0, |text| text.parts.len())))?;
        let res = self.resolver_after();
        let master = res.master_step(after_at).ok().flatten().and_then(|step| res.shape(&step.shape));
        let earlier = marked(before);
        let lost =
            named.into_iter().find(|mark| !earlier.contains(mark) && !holds(after, *mark) && !master.is_some_and(|master| holds(master, *mark)));
        Ok(lost.map_or(0, |(section, ix)| {
            self.flag(Class::TextFormatting, || format!("the text of the file names the row {ix} of {section}, which is not there"))
        }))
    }
}

/// The rows past the first that the marks of the shape's text name.
fn marked(shape: &Shape) -> BTreeSet<Marked> {
    let parts = shape.text.iter().flat_map(|text| &text.parts);
    let named = parts.filter_map(|part| match part {
        TextPart::Cp(ix) => Some(("Character", *ix)),
        TextPart::Pp(ix) => Some(("Paragraph", *ix)),
        _ => None,
    });
    named.filter(|(_, ix)| *ix > 0).collect()
}

/// Whether the shape's own sheet holds the row.
fn holds(shape: &Shape, (section, ix): Marked) -> bool {
    shape.sheet.sections.iter().any(|held| held.name.as_str() == section && held.row(&RowKey::Ix(ix)).is_some())
}
