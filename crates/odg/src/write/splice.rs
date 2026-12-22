//! The splice: a part's bytes with a list of edits applied, every other byte copied as it was (the design's "Saving": a save never writes a whole part again).
//!
//! An edit replaces the bytes from `start` to `end` of the source with text, takes them out, or puts text at a place; a **move** takes a *unit* (an
//! element and the white space before it) out where it is and puts it where it goes, carrying every edit made inside it. The edits are applied in one
//! sweep in order of place: each byte is looked at once and copied once, so **the work is linear in the part** and in the text the edits add,
//! wherever the edits are. Each copy is counted ([`WriteWork::bytes_copied`]) and charged against [`Limits::max_write_bytes`] before it is made. Two
//! edits that change the same byte, or one that reaches outside the source, are a fault of the caller and refuse the save. The edits made inside a
//! moved unit belong to its payload and may lie inside the place it is taken out of; a moved unit inside a moved unit is swept recursively, no deeper
//! than the elements nest.

pub(crate) mod attrs;
pub(crate) mod count;
pub(crate) mod package;
pub(crate) mod shapes;
pub(crate) mod styles;
mod sweep;
pub(crate) mod unique;

use std::collections::HashSet;

use super::{WriteError, WriteWork};
use crate::limits::Limits;
use crate::read::values::names::Ns;
use crate::write::elements::own::static_local;
use diacraft_sort::SharedSort as _;
use sweep::Sweep;
pub(crate) use sweep::{WORDS_XML_CHAR, has_bad_char};

/// The words of a refusal of a text with a carriage return: a reader takes a literal one for a line feed and a referenced one for white space, so
/// neither is the character the text had.
pub(crate) const WORDS_CARRIAGE_RETURN: &str = "a text with a carriage return (the file reads it as white space; a new line is a line feed)";

/// What an edit does at its place.
enum What {
    /// Puts this text where the bytes were (nothing for a removal).
    Text(String),
    /// Takes a unit out: the edits inside it are its payload's, and the sweep skips them here.
    MoveOut,
    /// Puts a unit, with the edits made inside it, here.
    MoveIn(usize),
}

struct Edit {
    start: usize,
    end: usize,
    what: What,
    /// The order the edit was made in, to keep edits at one place in that order.
    seq: usize,
    /// The edit goes before the others at its place (`insert_first`).
    first: bool,
}

/// An attribute the writer wrote on a start tag: where the tag is in the part the edits were made to, and which attribute (ODF's namespace and
/// local name). What the check of the bytes made reads back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct WrittenAttr {
    pub tag_start: usize,
    pub ns: Ns,
    pub local: &'static str,
}

/// A part's bytes and the edits to make in them. See the [module documentation](self).
pub(crate) struct Splicer<'a> {
    source: &'a [u8],
    edits: Vec<Edit>,
    units: Vec<(usize, usize)>,
    /// The attributes written, for the check of the part made.
    pub(crate) written: Vec<WrittenAttr>,
    /// The prefixes the edits declared on start tags, each by where its tag starts in the source: a tag is declared a prefix once, however many edits of it ask ([`Splicer::declare`]).
    declared: HashSet<(usize, String)>,
    /// An edit or a note could not be kept for want of memory: [`Splicer::apply`] refuses.
    starved: bool,
}

impl<'a> Splicer<'a> {
    pub(crate) fn new(source: &'a [u8]) -> Splicer<'a> {
        Splicer { source, edits: Vec::new(), units: Vec::new(), written: Vec::new(), declared: HashSet::new(), starved: false }
    }

    /// An edit is kept by `try_reserve`, never by the abort a `Vec` makes: memory that is not had is noted, and [`Splicer::apply`] refuses.
    fn push(&mut self, start: usize, end: usize, what: What) {
        self.push_at(start, end, what, false);
    }

    fn reserve_edit(&mut self) -> bool {
        if crate::fault::refuse_next_edit() {
            return false;
        }
        self.edits.try_reserve(1).is_ok()
    }

    fn push_at(&mut self, start: usize, end: usize, what: What, first: bool) {
        let seq = self.edits.len();
        if !self.reserve_edit() {
            self.starved = true;
            return;
        }
        self.edits.push(Edit { start, end, what, seq, first });
    }

    /// Notes that the attribute `local` of `ns` was written on the start tag at `tag_start` of the source.
    pub(crate) fn note_written(&mut self, tag_start: usize, ns: Ns, local: &str) {
        // Only an attribute the table owns is ever written, so every one has a name in the table.
        let Some(local) = static_local(local) else { return };
        if self.written.try_reserve(1).is_err() {
            self.starved = true;
            return;
        }
        self.written.push(WrittenAttr { tag_start, ns, local });
    }

    /// Declares `prefix` for `uri` on the start tag that starts at `tag_start` of the source, by an insertion at `at` (where the tag's attributes end): **once for a tag, however many edits ask**
    /// (found by the hostile-file sweeps: the editor makes one `TagEdit` for each edit of a shape, a connector's ends and its path are two, and each declared the prefix it had chosen
    /// for a namespace the place does not bind, so the tag held `xmlns:svg1` twice, which is not XML). Gives whether the declaration was made now; `false` for one the tag has from an
    /// earlier edit, which the caller's attribute under the prefix is written beside.
    ///
    /// The key is the tag and the prefix and not the scope: an element inside another that declares the same prefix again is a nested scope, which XML Namespaces allows, and has its
    /// own tag.
    pub(crate) fn declare(&mut self, tag_start: usize, at: usize, prefix: &str, uri: &str) -> bool {
        let key = (tag_start, prefix.to_owned());
        if self.declared.contains(&key) {
            return false;
        }
        if self.declared.try_reserve(1).is_err() {
            self.starved = true;
            return false;
        }
        self.declared.insert(key);
        self.insert(at, format!(" xmlns:{prefix}=\"{}\"", escape_value(uri, b'"')));
        true
    }

    /// [`Splicer::declare`] for each declaration of `text`, which the writer made in the form ` xmlns:prefix="uri"` ([`declarations_of`]): the declarations that a page's comments need
    /// beside the ones an edit of the page's tag made. Text that is not in that form is put as it is (the writer makes no other).
    pub(crate) fn declare_text(&mut self, tag_start: usize, at: usize, text: &str) {
        match declarations_of(text) {
            Some(list) => {
                for (prefix, uri) in list {
                    self.declare(tag_start, at, prefix, uri);
                }
            }
            None => self.insert(at, text.to_owned()),
        }
    }

    /// How many edits are waiting: what a caller that writes some may compare before and after, to tell whether it changed anything.
    pub(crate) fn edits_len(&self) -> usize {
        self.edits.len()
    }

    /// Replaces the bytes from `start` to `end` with `text`.
    pub(crate) fn replace(&mut self, start: usize, end: usize, text: String) {
        self.push(start, end, What::Text(text));
    }

    /// Takes the bytes from `start` to `end` out.
    pub(crate) fn remove(&mut self, start: usize, end: usize) {
        self.push(start, end, What::Text(String::new()));
    }

    /// Puts `text` at `at`, after any text put there before.
    pub(crate) fn insert(&mut self, at: usize, text: String) {
        self.push(at, at, What::Text(text));
    }

    /// Puts `text` at `at`, **before** any text put there by [`Splicer::insert`] or any other edit made before it: a declaration that must come first where
    /// something else is put too (a flat drawing's `office:font-face-decls`, which stands before the `office:automatic-styles` a save makes at the same place).
    pub(crate) fn insert_first(&mut self, at: usize, text: String) {
        self.push_at(at, at, What::Text(text), true);
    }

    /// Takes the unit from `unit.0` to `unit.1` out of its place and puts it at `to`, with the edits made inside it.
    pub(crate) fn move_unit(&mut self, unit: (usize, usize), to: usize) {
        let id = self.units.len();
        self.units.push(unit);
        self.push(unit.0, unit.1, What::MoveOut);
        self.push(to, to, What::MoveIn(id));
    }

    /// Takes the bytes from `unit.0` to `unit.1` out, **and the edits made inside them with it**, but for units that are moved out of it: what a removal with [`Splicer::move_unit`]s of
    /// elements inside it is (an element taken away whose members move elsewhere). [`Splicer::remove`] refuses edits inside the bytes it takes out.
    pub(crate) fn drop_unit(&mut self, unit: (usize, usize)) {
        self.push(unit.0, unit.1, What::MoveOut);
    }

    /// A clean, empty plan leaves the original bytes in place. An admission failure is reported even when no edit was retained.
    pub(crate) fn apply_if_changed(self, work: &mut WriteWork, limits: &Limits) -> Result<Option<Vec<u8>>, WriteError> {
        if self.edits.is_empty() && !self.starved {
            return Ok(None);
        }
        self.apply(work, limits).map(Some)
    }

    /// The part with every edit made. Refuses edits that overlap or reach outside the source, and a part past the write cap, with nothing
    /// made; counts every byte copied and every edit.
    pub(crate) fn apply(mut self, work: &mut WriteWork, limits: &Limits) -> Result<Vec<u8>, WriteError> {
        work.check_steps()?;
        if self.starved {
            return Err(WriteError::Limit { what: "memory for the edits to a part", max: self.edits.len() as u64 });
        }
        work.edits = work.edits.saturating_add(self.edits.len() as u64);
        if self.edits.len() > limits.max_write_edits {
            return Err(WriteError::Limit { what: "edits to one part", max: limits.max_write_edits as u64 });
        }
        // At one place: the insertions first, then the unit taken out there, then the edits of its own bytes that start at its first byte (they are its payload's).
        let rank = |e: &Edit| match e.what {
            _ if e.end == e.start => 0u8,
            What::MoveOut => 1,
            _ => 2,
        };
        self.edits.shared_sort_by_key(|e| (e.start, rank(e), e.end, !e.first, e.seq));
        if self.edits.iter().any(|e| e.start > e.end || e.end > self.source.len()) {
            return Err(WriteError::Mismatch("an edit reaches outside the part"));
        }
        let mut out = Vec::new();
        out.try_reserve(self.source.len()).map_err(|_| WriteError::Limit { what: "memory for a part", max: self.source.len() as u64 })?;
        let sweep = Sweep { source: self.source, edits: &self.edits, units: &self.units, limits };
        sweep.run(0, self.source.len(), false, 0, &mut out, work)?;
        Ok(out)
    }
}

/// Whether a text can be written in a file: it holds no character XML 1.0 does not allow, and no carriage return.
pub(crate) fn writable_text(text: &str) -> Result<(), &'static str> {
    if has_bad_char(text) {
        return Err(WORDS_XML_CHAR);
    }
    if text.contains('\r') {
        return Err(WORDS_CARRIAGE_RETURN);
    }
    Ok(())
}

/// What a character of an attribute value is written as in `quote`'s quotes, when it is not itself.
pub(crate) fn escaped(c: char, quote: u8) -> Option<&'static str> {
    match c {
        '&' => Some("&amp;"),
        '<' => Some("&lt;"),
        '"' if quote == b'"' => Some("&quot;"),
        '\'' if quote == b'\'' => Some("&apos;"),
        '\n' => Some("&#10;"),
        '\r' => Some("&#13;"),
        '\t' => Some("&#9;"),
        _ => None,
    }
}

/// Text as an attribute value in double quotes: `&`, `<` and `"` escaped, a line feed, a carriage return and a tab as references (a literal one
/// would read back as a space).
pub(crate) fn escape_value(text: &str, quote: u8) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match escaped(c, quote) {
            Some(reference) => out.push_str(reference),
            None => out.push(c),
        }
    }
    out
}

/// The declarations in `text`, each as `(prefix, uri)`, when `text` is nothing but declarations in the form the writer makes them (` xmlns:prefix="uri"`, one space before each, no
/// quote in the URI, which is one of ODF's or DiaCraft's); `None` for any other text. The empty text holds none.
pub(crate) fn declarations_of(text: &str) -> Option<Vec<(&str, &str)>> {
    let mut found = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let (prefix, after) = rest.strip_prefix(" xmlns:")?.split_once("=\"")?;
        let (uri, tail) = after.split_once('"')?;
        if prefix.is_empty() || prefix.contains([' ', '=', '"', '<', '>', '&']) || uri.contains(['<', '&']) {
            return None;
        }
        found.try_reserve(1).ok()?;
        found.push((prefix, uri));
        rest = tail;
    }
    Some(found)
}

/// `first`, then the declarations of `more` whose prefix `first` does not declare: what two sets of declarations for one new start tag come to (a new page's own and its comments').
/// A text that is not declarations in the writer's form is put after as it is.
pub(crate) fn merged_declarations(first: &str, more: &str) -> String {
    let (Some(held), Some(list)) = (declarations_of(first), declarations_of(more)) else { return format!("{first}{more}") };
    let mut out = first.to_owned();
    let mut seen: HashSet<&str> = held.iter().map(|(prefix, _)| *prefix).collect();
    for (prefix, uri) in list {
        if seen.insert(prefix) {
            out.push_str(&format!(" xmlns:{prefix}=\"{uri}\""));
        }
    }
    out
}

/// The bytes [`escape_value`] writes for `text`, counted without making them: what a value costs the memory a save holds before it is made.
pub(crate) fn escaped_len(text: &str, quote: u8) -> u64 {
    text.chars().fold(0u64, |sum, c| sum.saturating_add(escaped(c, quote).map_or(c.len_utf8(), str::len) as u64))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/write/splice/tests.rs"]
mod tests;
