//! The links of a chain: their marks, their text and the pairs of nodes they join.

use super::Parser;
use crate::arrow::{self, Mark, Opening, Stroke};
use crate::draft::{DraftLink, joined};
use crate::error::Refusal;
use crate::ident;
use crate::label::Written;
use crate::limits::MAX_LINKS;
use crate::style::Style;

/// The starts of a link that a line may begin with. A circle or a cross is none: there it is the first letter of a node.
const STARTS: [&str; 7] = ["--", "==", "-.", "~~~", "<--", "<==", "<-."];

/// A link before the nodes it joins are known.
pub(super) struct Arrow<'a> {
    at: usize,
    id: Option<&'a str>,
    stroke: Stroke,
    begin: Option<Mark>,
    end: Option<Mark>,
    label: Option<Written<'a>>,
}

impl<'a> Parser<'a> {
    /// The link after a node, with the blanks and line ends after it. `None` where the statement goes no further.
    pub(super) fn link(&mut self) -> Result<Option<Arrow<'a>>, Refusal> {
        let mut next = self.cursor;
        next.skip_blanks();
        if next.peek() == Some('\n') {
            // A link on the line after a node belongs to it, since no statement starts with one.
            next.skip_space();
            if !STARTS.iter().any(|start| next.rest().starts_with(start)) {
                return Ok(None);
            }
        }
        let at = next.at;
        let mut named = next;
        let id = named.take(ident::start(named.rest()).len());
        let id = (!id.is_empty() && named.eat("@") && named.peek() != Some('{')).then(|| {
            named.skip_blanks();
            next = named;
            id
        });
        let Some((opening, length)) = arrow::opening(next.rest().as_bytes()) else {
            return if id.is_some() { Err(Refusal::syntax(at, "a link such as --> is expected after the id of a link")) } else { Ok(None) };
        };
        next.take(length);
        self.cursor = next;
        let (stroke, begin, end, label) = match opening {
            Opening::Whole { stroke: stroke @ Stroke::Invisible, begin, end } => (stroke, begin, end, None),
            Opening::Whole { stroke, begin, end } => (stroke, begin, end, self.piped()?),
            Opening::BeforeText { stroke, begin } => {
                let (end, label) = self.middle(at, stroke)?;
                (stroke, begin, end, Some(label))
            }
        };
        if !arrow::agree(begin, end) {
            return Err(Refusal::syntax(at, "a link with a mark where it begins has the same mark at its end: <-->, o--o or x--x"));
        }
        self.cursor.skip_space();
        Ok(Some(Arrow { at, id, stroke, begin, end, label }))
    }

    /// The text in bars after a whole link: `-->|text|`.
    fn piped(&mut self) -> Result<Option<Written<'a>>, Refusal> {
        let mut after = self.cursor;
        after.skip_blanks();
        let at = after.at;
        if !after.eat("|") {
            return Ok(None);
        }
        let label = match Written::quoted(&mut after)? {
            Some(label) => {
                after.skip_space();
                label
            }
            None => Written::plain(after.take_while(|c| c != '|' && c != '"')),
        };
        if !after.eat("|") {
            return Err(Refusal::syntax(at, "the bar before the text of a link is not closed by another, or the text holds a quote"));
        }
        self.cursor = after;
        Ok(Some(label))
    }

    /// The text in the middle of the link that starts at `at`, and the mark at the link's end: `-- text -->`.
    fn middle(&mut self, at: usize, stroke: Stroke) -> Result<(Option<Mark>, Written<'a>), Refusal> {
        let unended = || Refusal::syntax(at, "the text of a link is expected between its two parts on one line, as in A -- text --> B");
        self.cursor.skip_blanks();
        if self.cursor.peek() == Some('"')
            && let Some(label) = Written::quoted(&mut self.cursor)?
        {
            self.cursor.skip_blanks();
            let (end, length) = arrow::closing(self.cursor.rest().as_bytes(), stroke).ok_or_else(unended)?;
            self.cursor.take(length);
            return Ok((end, label));
        }
        let (text, (end, length)) = arrow::find_closing(self.cursor.rest(), stroke).ok_or_else(unended)?;
        let label = Written::plain(self.cursor.take(text));
        self.cursor.take(length);
        Ok((end, label))
    }

    /// Joins each node of `from` to each of `to` by `arrow`. They are counted before one is made.
    pub(super) fn join(&mut self, from: &[usize], to: &[usize], arrow: &Arrow<'a>) -> Result<(), Refusal> {
        let first = self.draft.links.len();
        if joined(first, from.len(), to.len()).is_none() {
            return Err(Refusal::too_large(arrow.at, format!("it has more than {MAX_LINKS} links")));
        }
        if let Some(id) = arrow.id {
            self.draft.link_ids.entry(id).or_insert(first);
        }
        let label = arrow.label.clone().map(|label| {
            self.draft.labels.push(label);
            self.draft.labels.len().saturating_sub(1)
        });
        let Arrow { stroke, begin, end, .. } = *arrow;
        for from in from {
            self.draft.links.extend(to.iter().map(|to| DraftLink { from: *from, to: *to, stroke, begin, end, label, style: Style::default() }));
        }
        Ok(())
    }
}
