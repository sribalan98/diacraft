//! Quotes round a shape's name that a formula does not need are dropped when the formula is entered (`docs/commands/sheet.md` "Quotes
//! round a name").
//!
//! A name in single quotes that begins a sheet qualifier (`'X'!`, `'X'.7!`) is written bare only when the parser reads it bare as that one name, it
//! is no reserved word, function or section, it reads the same shape without the quotes on the sheet written, and the whole formula keeps its
//! references. Only an entry is rewritten (`sheet.set_cell`, `sheet.set_cells`: [`crate::draw::sheet::apply_entered`]); a formula read from a file or
//! written by a command is kept as it is.
//!
//! A text with no `'` and `!` is not read again, and one locator serves all the writes of a call. The work has a budget of its own, past which the
//! quotes stay: an entry is never refused for them.

use std::collections::HashSet;
use std::sync::{Arc, OnceLock};

use diacraft_calc::{Budget, EvalCtx, EvalOptions, Locator, function_names};
use diacraft_doc::{Document, SECTION_SPELLINGS, SheetRef};
use diacraft_formula::{
    CellRef, Expr, Formula, Qualifier, QuotedQualifier, RefSpan, Segment, parse, parse_with_budget, quoted_qualifiers, reference_spans,
};

/// The words a qualifier reads as something other than the name of a shape, in any letter case.
const WORDS: [&str; 8] = ["Sheet", "Pages", "Masters", "Styles", "ThePage", "TheDoc", "TRUE", "FALSE"];

/// A cell every sheet can be asked for: only the sheet a reference finds is looked at.
const ANY_CELL: &str = "Width";

/// The reader of the entries of one call.
pub(in crate::draw) struct Entered<'d, 'c> {
    locator: Locator<'d, 'c>,
}

impl<'d, 'c> Entered<'d, 'c> {
    /// A reader of entries into the cells of `doc`, as it is before the call writes.
    pub(in crate::draw) fn new(doc: &'d Document, ctx: &'c mut EvalCtx) -> Entered<'d, 'c> {
        Entered { locator: Locator::new(doc, ctx) }
    }

    /// The formula `typed` into a cell of `sheet` as it is kept: with the quotes it does not need dropped. `nodes_left` is what the call has left of its parts of
    /// formulas once `typed` is counted: a name without its quotes may be two parts where it was one, and the quotes stay where the formula then no longer fits.
    pub(in crate::draw) fn formula(&mut self, sheet: &SheetRef, typed: Arc<Formula>, nodes_left: &mut usize) -> Arc<Formula> {
        let Some(text) = self.text(sheet, &typed.source) else { return typed };
        let room = nodes_left.saturating_add(typed.node_count());
        let bare = parse_with_budget(&text, room);
        if !bare.is_parsed() || !same_references(&typed.source, &text) {
            return typed;
        }
        *nodes_left = room.saturating_sub(bare.node_count());
        Arc::new(bare)
    }

    /// The text of `source` with the quotes it does not need dropped; `None` when it keeps them all.
    fn text(&mut self, sheet: &SheetRef, source: &str) -> Option<String> {
        if !source.contains('\'') || !source.contains('!') {
            return None;
        }
        let mut out = String::new();
        let mut copied = 0_usize;
        for quoted in quoted_qualifiers(source).ok()? {
            let Some(name) = self.needless(sheet, &quoted) else { continue };
            out.push_str(source.get(copied..quoted.name.start)?);
            out.push_str(&name);
            copied = quoted.name.end;
        }
        if copied == 0 {
            return None;
        }
        out.push_str(source.get(copied..)?);
        Some(out)
    }

    /// The name inside the quotes of `quoted`, when it needs none in a cell of `sheet`.
    fn needless(&mut self, sheet: &SheetRef, quoted: &QuotedQualifier) -> Option<Arc<str>> {
        let (last, before) = quoted.chain.split_last()?;
        let Qualifier::Path(part) = last else { return None };
        let (first, after) = part.split_first()?;
        if first.index.is_some() || after.len() > 1 || after.iter().any(|s| s.index.is_some()) {
            return None;
        }
        let mut bare = bare_segments(&first.name)?;
        // A name that is a word, a point and digits is the whole qualifier: with a number after it, it would read as three parts.
        if bare.len() > 1 && !after.is_empty() {
            return None;
        }
        if bare.first().is_none_or(|word| reserved(&word.name)) {
            return None;
        }
        bare.extend_from_slice(after);
        let with_quotes = self.sheet_read(sheet, quoted.chain.clone())?;
        if !matches!(with_quotes, SheetRef::Shape(_)) {
            return None;
        }
        let mut chain = before.to_vec();
        chain.push(Qualifier::Path(bare));
        (self.sheet_read(sheet, chain)? == with_quotes).then(|| Arc::clone(&first.name))
    }

    /// The sheet the qualifiers `chain` name in a formula on `sheet`.
    fn sheet_read(&mut self, sheet: &SheetRef, chain: Vec<Qualifier>) -> Option<SheetRef> {
        let reference = CellRef { qualifiers: chain, path: vec![Segment::new(ANY_CELL)] };
        self.locator.locate(sheet, &reference).map(|(found, _)| found)
    }
}

/// The context a call's entries are read in.
pub(in crate::draw) fn context() -> EvalCtx {
    EvalCtx::new(EvalOptions::default(), Budget::default())
}

/// The parts the parser makes of `name` written bare before a `!`, when it reads it as that one name: its parts, joined by points, are `name`, none has an index, and nothing else
/// comes out of it (a space at an end, a word operator, a call, a second qualifier all make another tree).
fn bare_segments(name: &str) -> Option<Vec<Segment>> {
    if name.contains('\'') {
        return None;
    }
    let Ok(Expr::Ref(read)) = parse(&format!("{name}!{ANY_CELL}")).ast else { return None };
    let [Qualifier::Path(segments)] = read.qualifiers.as_slice() else { return None };
    let fits = segments.iter().all(|segment| segment.index.is_none()) && name.split('.').eq(segments.iter().map(|segment| &*segment.name));
    fits.then(|| segments.clone())
}

/// Whether `rewritten` has the references `typed` has: as many, each the same text once the quotes are left out. A reference that was a name in quotes and is now bare is the
/// same reference; one that has taken in the words before it, or been split, is not.
fn same_references(typed: &str, rewritten: &str) -> bool {
    let (Ok(before), Ok(after)) = (reference_spans(typed), reference_spans(rewritten)) else { return false };
    let plain = |text: &str, span: &RefSpan| text.get(span.start..span.end).map(|read| read.replace('\'', ""));
    before.len() == after.len()
        && before.iter().zip(&after).all(|(old, new)| {
            let (old, new) = (plain(typed, old), plain(rewritten, new));
            old.is_some() && old == new
        })
}

/// Whether `word` means something of its own before a `!`, or is the name of a function or of a section: its quotes stay.
fn reserved(word: &str) -> bool {
    static FUNCTIONS: OnceLock<HashSet<String>> = OnceLock::new();
    let functions = FUNCTIONS.get_or_init(|| function_names().into_iter().map(str::to_ascii_uppercase).collect());
    let geometry = word
        .get(.."Geometry".len())
        .is_some_and(|head| head.eq_ignore_ascii_case("Geometry") && word.bytes().skip(head.len()).all(|b| b.is_ascii_digit()));
    geometry
        || WORDS.iter().any(|w| word.eq_ignore_ascii_case(w))
        || SECTION_SPELLINGS.iter().any(|(spelling, element)| word.eq_ignore_ascii_case(spelling) || word.eq_ignore_ascii_case(element))
        || functions.contains(&word.to_ascii_uppercase())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/data/entry_names/tests.rs"]
mod tests;
