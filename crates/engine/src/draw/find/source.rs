//! The text of a shape that Find can look in, and what a replacement of each would be: up to four kinds of place ([`Kind`]), in this order, the
//! shape's name, its text, its Shape Data and its User cells.
//!
//! What each place is and which cells hold text are in `docs/commands/text.md`, "Find and Replace": a shape with no `Text` of its own shows its
//! master shape's, and an empty one of its own shows none; a cell a formula works out with no saved value is
//! searched by what the formula works out to. What a replacement may do is held with the place ([`How`]): a text's matches that touch the result of a
//! field are left, a cell a formula works out is left, and the others are written. The reasons are words, [`Why`].

mod why;
mod within;

pub use why::Why;
pub use within::Within;

use std::borrow::Cow;

use diacraft_doc::{CellAddr, CellName, FormulaSlot, Owner, Reading, RowKey, SectionKey, ShapeRef, SheetRef, Text, TextPart};

use super::pattern::{Refused, Work};
use super::walk::Visit;
use crate::draw::text_edit::master_text;
use crate::draw::worked::Worked;

/// The steps a row of shape data costs to read: it is merged from the shape, its master and the styles, and its cells are resolved. **Measured** (`find_cost_timed_against_a_yardstick`): a row is
/// about 2.5 microseconds, and a step of the character loop about 5 nanoseconds, so a row is charged 400.
pub const ROW_STEPS: u64 = 400;

/// The most rows of one section that one shape may have for Find to read them: a shape of a hostile file may inherit a section of hundreds of thousands.
pub const MAX_ROWS_PER_SHAPE: usize = 20_000;

/// What kind of place a piece of text is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Name,
    Text,
    Data,
    User,
}

/// How a cell of a row holds its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CellHow {
    /// No formula: the value is the text.
    Constant,
    /// A formula that is one quoted string.
    Literal,
    /// Any other formula.
    Computed,
}

/// How a place is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum How {
    Name,
    /// The text of the shape, and where its fields' results are in it (`(start, end)` in characters of what it shows).
    Text {
        fields: Vec<(usize, usize)>,
    },
    Cell {
        key: RowKey,
        how: CellHow,
    },
}

/// One place of a shape, with its text.
pub(crate) struct Source<'a> {
    pub kind: Kind,
    /// The row's name, for a data or user cell.
    pub row: Option<String>,
    pub text: Cow<'a, str>,
    pub how: How,
    /// The parts of a text, which a replacement rewrites: the shape's own, or its master shape's when it is [`Source::inherited`], each field showing the shape's own row.
    /// Empty for the other places.
    pub parts: Cow<'a, [TextPart]>,
    /// The shape holds no `Text` of its own and shows its master shape's: a replacement gives the shape a text of its own, made of these parts with the change in them.
    pub inherited: bool,
}

/// What a text shows, and where its fields' results are in it, as `(start, end)` in characters.
type Shown<'a> = (Cow<'a, str>, Vec<(usize, usize)>);

impl Kind {
    /// The word the commands use.
    pub fn word(self) -> &'static str {
        match self {
            Kind::Name => "shape_name",
            Kind::Text => "text",
            Kind::Data => "shape_data",
            Kind::User => "user_cell",
        }
    }

    /// The kind a word names.
    pub fn from_word(word: &str) -> Option<Kind> {
        [Kind::Name, Kind::Text, Kind::Data, Kind::User].into_iter().find(|k| k.word() == word)
    }

    fn section(self) -> Option<&'static str> {
        match self {
            Kind::Data => Some("Property"),
            Kind::User => Some("User"),
            _ => None,
        }
    }
}

/// The text a formula that is one quoted string stands for: `"a ""b"""` is `a "b"`.
pub(crate) fn literal_of(source: &str) -> Option<String> {
    let inner = source.trim().strip_prefix('"')?.strip_suffix('"')?;
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '"' && chars.next() != Some('"') {
            return None;
        }
        out.push(c);
    }
    Some(out)
}

/// `text` as a formula that is one quoted string.
pub(crate) fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len().saturating_add(2));
    out.push('"');
    for c in text.chars() {
        if c == '"' {
            out.push('"');
        }
        out.push(c);
    }
    out.push('"');
    out
}

/// The `Text` of the master shape of the shape in `visit`, which it shows when it holds none of its own, found by the search's one reader. **A master's text is read again for each
/// shape that asks for it**, markers included, so each is charged a step for each part before the parts are read: a master of a great many parts and a great many instances is a long
/// search, which the budget must see.
pub(super) fn master_text_of<'a>(worked: &Worked<'a>, visit: &Visit<'a, '_>, work: &mut Work) -> Result<Option<&'a Text>, Refused> {
    // Only a shape linked to a master, or to a shape of one, has a master shape.
    if visit.shape.master.is_none() && visit.shape.master_shape.is_none() {
        return Ok(None);
    }
    let at = ShapeRef { owner: Owner::Page(visit.page), path: visit.path.to_vec() };
    let Some(master) = master_text(worked.resolver(), &at) else { return Ok(None) };
    work.charge(u64::try_from(master.parts.len()).unwrap_or(u64::MAX))?;
    Ok(Some(master))
}

/// What the parts of a text show, and where the fields' results are in it. A text with one run of characters and no field is borrowed.
fn shown_text(parts: &[TextPart]) -> Option<Shown<'_>> {
    let mut only: Option<&str> = None;
    let mut pieces = 0_usize;
    let mut has_field = false;
    for part in parts {
        match part {
            TextPart::Chars(s) => {
                pieces += 1;
                only = Some(s);
            }
            TextPart::Fld { .. } => has_field = true,
            _ => {}
        }
    }
    if pieces == 0 && !has_field {
        return None;
    }
    if pieces == 1 && !has_field {
        return only.map(|s| (Cow::Borrowed(s), Vec::new()));
    }
    let mut out = String::new();
    let mut fields = Vec::new();
    let mut at = 0_usize;
    for part in parts {
        match part {
            TextPart::Chars(s) => {
                out.push_str(s);
                at = at.saturating_add(s.chars().count());
            }
            TextPart::Fld { text, .. } => {
                let n = text.chars().count();
                if n > 0 {
                    fields.push((at, at.saturating_add(n)));
                }
                out.push_str(text);
                at = at.saturating_add(n);
            }
            _ => {}
        }
    }
    Some((Cow::Owned(out), fields))
}

/// The bytes the parts of a text hold, for the charge before it is read.
fn text_bytes(parts: &[TextPart]) -> usize {
    parts
        .iter()
        .map(|p| match p {
            TextPart::Chars(s) => s.len(),
            TextPart::Fld { text, .. } => text.len(),
            _ => 0,
        })
        .fold(0, usize::saturating_add)
}

/// The places of the shape in `visit` that `within` asks for, in order, each with its text. Charged to `work` before they are read. `worked` is the search's one reader of the
/// document, so that an evaluator is made once for a search however many cells it works out, and a master is mapped once however many shapes show its text.
pub(crate) fn sources<'a>(worked: &Worked<'a>, visit: &Visit<'a, '_>, within: Within, work: &mut Work) -> Result<Vec<Source<'a>>, Refused> {
    let mut out: Vec<Source<'a>> = Vec::new();
    let shape = visit.shape;
    if within.name
        && let Some(name) = shape.name.as_deref().filter(|n| !n.is_empty()).or_else(|| shape.name_u.as_deref().filter(|n| !n.is_empty()))
    {
        out.push(Source { kind: Kind::Name, row: None, text: Cow::Borrowed(name), how: How::Name, parts: Cow::Borrowed(&[]), inherited: false });
    }
    if within.text {
        // The text the shape shows: its own `Text`, even an empty one, and with none its master shape's, whose fields show the shape's own rows.
        let (parts, inherited): (Cow<'a, [TextPart]>, bool) = match &shape.text {
            Some(own) => (Cow::Borrowed(own.parts.as_slice()), false),
            None => match master_text_of(worked, visit, work)? {
                Some(master) => {
                    let at = ShapeRef { owner: Owner::Page(visit.page), path: visit.path.to_vec() };
                    (diacraft_calc::inherited_parts(worked.resolver(), &at, &master.parts), true)
                }
                None => (Cow::Borrowed(&[][..]), true),
            },
        };
        work.charge(u64::try_from(text_bytes(&parts) / 8).unwrap_or(u64::MAX))?;
        // A text borrowed from the drawing is read where it is; one made for the shape is copied out of the parts it is made of.
        let shown = match &parts {
            Cow::Borrowed(held) => {
                let held: &'a [TextPart] = held;
                shown_text(held)
            }
            Cow::Owned(made) => shown_text(made).map(|(text, fields)| (Cow::Owned(text.into_owned()), fields)),
        };
        if let Some((text, fields)) = shown
            && !text.is_empty()
        {
            out.push(Source { kind: Kind::Text, row: None, text, how: How::Text { fields }, parts, inherited });
        }
    }
    if within.rows() {
        let at = SheetRef::Shape(ShapeRef { owner: Owner::Page(visit.page), path: visit.path.to_vec() });
        for kind in [Kind::Data, Kind::User] {
            if within.has(kind)
                && let Some(section) = kind.section()
            {
                rows_of(worked, &at, kind, section, &mut out, work)?;
            }
        }
    }
    Ok(out)
}

/// The `Value` cells of the rows of one section of the shape at `at`, as places.
fn rows_of<'a>(worked: &Worked<'a>, at: &SheetRef, kind: Kind, section: &str, out: &mut Vec<Source<'a>>, work: &mut Work) -> Result<(), Refused> {
    let resolver = worked.resolver();
    let key = SectionKey::new(section, None);
    let held = resolver.rows_held(at, &key).unwrap_or(0);
    if held == 0 {
        return Ok(());
    }
    work.charge(u64::try_from(held).unwrap_or(u64::MAX).saturating_mul(ROW_STEPS))?;
    // A shape with more rows than a shape has is left: its master is hostile, and what it would cost is the work budget's.
    let Some(Ok(rows)) = resolver.effective_rows_within(at, &key, MAX_ROWS_PER_SHAPE) else {
        work.note_unread();
        return Ok(());
    };
    for row in rows {
        let Some((_, value)) = row.cells.iter().find(|(name, _)| name.as_str() == "Value") else { continue };
        let literal = match value.formula.cell.map(|c| &c.formula) {
            Some(FormulaSlot::Local(f)) => Some(literal_of(&f.source).ok_or(())),
            _ => None,
        };
        let held_text = value.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text());
        let (text, how): (Cow<'a, str>, CellHow) = match (literal, held_text) {
            (Some(Ok(text)), _) => (Cow::Owned(text), CellHow::Literal),
            (Some(Err(())), Some(text)) => (Cow::Borrowed(text), CellHow::Computed),
            // No value saved beside the formula: what it works out to, or no place.
            (Some(Err(())), None) => {
                let addr = CellAddr { section: Some(key.clone()), row: Some(row.key.clone()), cell: CellName::new("Value") };
                match worked.text_of(at, &addr, value) {
                    Some(text) => (Cow::Owned(text), CellHow::Computed),
                    None => continue,
                }
            }
            (None, Some(text)) => (Cow::Borrowed(text), CellHow::Constant),
            (None, None) => continue,
        };
        if text.is_empty() {
            continue;
        }
        let name = match &row.key {
            RowKey::Name(n) => n.to_string(),
            RowKey::Ix(ix) => ix.to_string(),
        };
        out.push(Source { kind, row: Some(name), text, how: How::Cell { key: row.key.clone(), how }, parts: Cow::Borrowed(&[]), inherited: false });
    }
    Ok(())
}

/// Whether the text `new`, written to a cell that held text, still reads as text: a number would change what the cell is.
pub(super) fn stays_text(new: &str) -> bool {
    !matches!(diacraft_doc::Value::from_text(new).reading(), Reading::Number(_) | Reading::Infinite { .. })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/find/source/tests.rs"]
mod tests;
