//! The placeholders of a label: `%name%` in the text of a cell whose wrapper says `placeholders="1"`, and `%%`, a percent sign.
//!
//! **What a name becomes** is [`lookup`](super::lookup)'s answer: a field, or a copy of the text at import. `%date%`, `%time%` and `%timestamp%` need a clock,
//! which a read has none of (a drawing read twice is the same drawing), so they are left as written and counted with the copies.
//!
//! **The scan** goes along a run's text once. A candidate that is not replaced leaves its first `%` as text, and the scan goes on **from the text after it**, so
//! that the closing `%` can open the next: `50% of %owner%` replaces `%owner%`. Each step takes at least a character off what is left, so the scan is linear.
//!
//! **The budget.** At most [`Limits::max_placeholders`](crate::Limits) candidates in a label: past them the rest is left as written and counted in
//! `drawio_placeholder_frozen`. A name asked in a label is looked up once, and the text a label comes to is cut at the cap of a label (`drawio_label_too_long`).

use std::collections::HashMap;

use diacraft_container::text::turns_text_round;

use super::lookup::{Ask, Found, Lookups, cut};
use crate::error::DrawioError;
use crate::html::LINE_BREAK;
use crate::model::PageFacts;
use crate::read::cells::{Cell, CellId};
use crate::read::decode::keep_char;
use crate::report::{Reading, Unit};

/// The longest name whose answer a label keeps for its other placeholders.
const MEMO_NAME_BYTES: usize = 256;

/// What a field of a shape reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::model) enum Kind {
    /// The shape's own property at this place among its properties: `Prop.<row>`.
    Prop(usize),
    /// `PAGENAME()`.
    PageName,
    /// `PAGENUMBER()`.
    PageNumber,
    /// `PAGECOUNT()`.
    PageCount,
    /// `FILENAME()`.
    FileName,
}

/// A piece of a run's text once its placeholders are read: characters, or a field with the text it shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::model) enum Piece {
    Text(String),
    Field(Kind, String),
}

/// The placeholders of one label, read run by run: what is left to ask, the room that is left, and what was noted.
pub(in crate::model) struct Expander<'a> {
    facts: &'a PageFacts<'a>,
    cell: &'a Cell,
    cid: CellId,
    /// The cell is the shape being made: a property of it is a field. Else it is copied.
    own: bool,
    /// Fields are made (a label); else every name that has a text is copied (a tooltip, which holds no field).
    fields: bool,
    /// Candidates the label may still name.
    remaining: usize,
    /// A candidate exceeded the limit. Every later run is copied literally, including percent escapes.
    past_limit: bool,
    /// Bytes the label may still hold.
    room: usize,
    memo: HashMap<String, Found<'a>>,
    /// A copy was made, or a placeholder was left as written that could not be replaced: the label is counted in `drawio_placeholder_frozen`.
    pub(in crate::model) frozen: bool,
    /// A text was cut to the room of the label: the label is counted in `drawio_label_too_long`.
    pub(in crate::model) cut: bool,
}

/// How the line feeds of a value are put in a text.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Breaks {
    /// A copy: a line feed, with or without its carriage return, is the soft break U+2028.
    Soft,
    /// A field: the value as the property holds it.
    Kept,
}

/// What the scan does with a candidate.
enum Step {
    /// Replaced: go on after the closing `%`.
    Done,
    /// Left as written: go on from the text after the opening `%`.
    Left,
}

impl<'a> Expander<'a> {
    /// An expander for the label of `cell` (at `cid`), with `room` bytes to fill. `own` says that the cell's properties are the shape's rows; `fields` that a field may be made.
    pub(in crate::model) fn new(
        facts: &'a PageFacts<'a>,
        (cell, cid): (&'a Cell, CellId),
        (own, fields): (bool, bool),
        room: usize,
        max: usize,
    ) -> Expander<'a> {
        Expander { facts, cell, cid, own, fields, remaining: max, past_limit: false, room, memo: HashMap::new(), frozen: false, cut: false }
    }

    /// Takes in `s`, cut to what is left of the room.
    fn push(&mut self, plain: &mut String, s: &str) {
        let take = cut(s, self.room);
        plain.push_str(take);
        self.room = self.room.saturating_sub(take.len());
        if take.len() < s.len() {
            self.cut = true;
        }
    }

    /// What `name` stands for, kept for the label.
    fn found(&mut self, reading: &mut Reading<'_>, lookups: &mut Lookups, name: &str) -> Result<Found<'a>, DrawioError> {
        if let Some(known) = self.memo.get(name) {
            reading.charge(Unit::LabelSteps, 1)?;
            return Ok(known.clone());
        }
        let ask = Ask { graph: self.facts.text.graph, vars: self.facts.text.vars, cell: self.cell, cid: self.cid, own: self.own };
        let found = lookups.find(reading, &ask, name)?;
        if name.len() <= MEMO_NAME_BYTES {
            self.memo.insert(name.to_owned(), found.clone());
        }
        Ok(found)
    }

    /// A value as text, taken from `s` no further than the room of the label goes (a value is copied only as far as it can be used, so that a text of 32 MiB named a thousand times is not
    /// 32 GiB of copying), and a character that XML cannot hold or that turns text round is left out. **A copy** (`Breaks::Soft`) has a line feed, with or without its carriage return, as the soft break inside a
    /// paragraph (a line feed would end the paragraph, with no row for the next). **A field** (`Breaks::Kept`) has the property's own text, line feeds and all: it shows what the evaluator
    /// reads from the row and what the engine's refresh of a field shows, so that a full evaluation changes no cached value and a refresh no text. Charged for the bytes it takes before it
    /// takes them.
    fn take(&mut self, reading: &mut Reading<'_>, s: &str, breaks: Breaks) -> Result<String, DrawioError> {
        let part = cut(s, self.room);
        if part.len() < s.len() {
            self.cut = true;
        }
        reading.charge(Unit::LabelSteps, u64::try_from(part.len()).unwrap_or(u64::MAX))?;
        let mut out = String::with_capacity(part.len());
        let mut chars = part.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '\r' | '\n' if breaks == Breaks::Soft => {
                    if c == '\r' && chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                    out.push(LINE_BREAK);
                }
                c if keep_char(c) && !turns_text_round(c) => out.push(c),
                _ => {}
            }
        }
        Ok(out)
    }

    /// The text a field shows, or the copy a name stands for: `None` for a name that is left as written.
    fn shown(&mut self, reading: &mut Reading<'_>, found: &Found<'a>) -> Result<Option<(Option<Kind>, String)>, DrawioError> {
        let (name, number, count) = (self.facts.text.name, self.facts.text.number, self.facts.text.count);
        let fields = self.fields;
        let own = |ex: &Self, i: usize| ex.cell.user.as_deref().and_then(|u| u.props.get(i)).map_or("", |p| p.1.as_str());
        // What a field reads is shown as it is, and a copy has its line feeds as soft breaks.
        let breaks = if fields { Breaks::Kept } else { Breaks::Soft };
        Ok(Some(match found {
            Found::Own(i) => {
                let value = self.take(reading, own(self, *i), breaks)?;
                (fields.then_some(Kind::Prop(*i)), value)
            }
            Found::Text(s) => (None, self.take(reading, s, Breaks::Soft)?),
            Found::Made(s) => (None, self.take(reading, s, Breaks::Soft)?),
            Found::PageName => (fields.then_some(Kind::PageName), self.take(reading, name, breaks)?),
            Found::PageNumber => (fields.then_some(Kind::PageNumber), number.to_string()),
            Found::PageCount if fields => (Some(Kind::PageCount), count.to_string()),
            Found::FileName if fields => (Some(Kind::FileName), String::new()),
            Found::PageCount | Found::FileName | Found::Clock | Found::Nowhere => return Ok(None),
        }))
    }

    /// A candidate: what its name stands for, put in `plain` or `out`; or the text left as written.
    fn candidate(
        &mut self,
        reading: &mut Reading<'_>,
        lookups: &mut Lookups,
        name: &str,
        (plain, out): (&mut String, &mut Vec<Piece>),
    ) -> Result<Step, DrawioError> {
        let found = self.found(reading, lookups, name)?;
        let Some((kind, text)) = self.shown(reading, &found)? else {
            // A name that needs a clock, or the file's name or page count in a text that holds no field, is a placeholder the import could not replace; a name found nowhere is not.
            if matches!(found, Found::Clock | Found::PageCount | Found::FileName) {
                self.frozen = true;
            }
            return Ok(Step::Left);
        };
        match kind {
            Some(kind) => {
                if !plain.is_empty() {
                    out.push(Piece::Text(std::mem::take(plain)));
                }
                let mut shown = String::new();
                self.push(&mut shown, &text);
                out.push(Piece::Field(kind, shown));
            }
            None => {
                self.frozen = true;
                self.push(plain, &text);
            }
        }
        Ok(Step::Done)
    }

    /// Reads the placeholders of a run's text: the pieces it comes to. Charged for its bytes before the scan.
    pub(in crate::model) fn run(&mut self, reading: &mut Reading<'_>, lookups: &mut Lookups, text: &str) -> Result<Vec<Piece>, DrawioError> {
        reading.charge(Unit::LabelSteps, u64::try_from(text.len()).unwrap_or(u64::MAX).saturating_mul(2))?;
        let mut out: Vec<Piece> = Vec::new();
        let mut plain = String::new();
        let mut rest = text;
        while !self.past_limit
            && let Some(p) = rest.find('%')
        {
            self.push(&mut plain, rest.get(..p).unwrap_or(""));
            let from_here = rest.get(p..).unwrap_or("");
            let after = rest.get(p.saturating_add(1)..).unwrap_or("");
            if let Some(more) = after.strip_prefix('%') {
                self.push(&mut plain, "%");
                rest = more;
                continue;
            }
            let Some(q) = after.find('%') else {
                self.push(&mut plain, from_here);
                rest = "";
                break;
            };
            if self.remaining == 0 {
                // Past the cap: the rest of the label is as written.
                self.past_limit = true;
                self.frozen = true;
                rest = from_here;
                break;
            }
            self.remaining -= 1;
            let name = after.get(..q).unwrap_or("");
            match self.candidate(reading, lookups, name, (&mut plain, &mut out))? {
                Step::Done => rest = after.get(q.saturating_add(1)..).unwrap_or(""),
                Step::Left => {
                    self.push(&mut plain, "%");
                    rest = after;
                }
            }
        }
        self.push(&mut plain, rest);
        if !plain.is_empty() {
            out.push(Piece::Text(plain));
        }
        Ok(out)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/contents/placeholders/tests.rs"]
mod tests;
