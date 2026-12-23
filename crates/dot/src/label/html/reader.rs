//! A label as it is read.

use super::{Label, Piece, Sink, Tag};
use crate::label::Align;
use crate::limits::MAX_HTML_DEPTH;

/// Where text stands: in a table outside its cells white space is none of the label's.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    Label,
    BetweenCells,
    Cell,
}

/// An element that is open.
#[derive(Clone, Copy)]
pub(super) struct Element<'a> {
    name: &'a str,
    place: Place,
    /// How a `BR` that does not say stands: the `BALIGN` of the cell it is in.
    lines: Align,
}

/// A label as it is read.
pub(super) struct Reader<'a> {
    pub(super) open: Vec<Element<'a>>,
    pub(super) sink: Sink,
    pub(super) has_table: bool,
    pub(super) label: Label,
}

impl<'a> Reader<'a> {
    fn here(&self) -> Element<'a> {
        self.open.last().copied().unwrap_or(Element { name: "", place: Place::Label, lines: Align::Centre })
    }

    fn text(&mut self, text: &str) {
        if self.here().place == Place::BetweenCells && text.trim().is_empty() {
            return;
        }
        for c in text.chars().filter(|c| !matches!(c, '\t' | '\n' | '\r' | '\u{B}' | '\u{C}')) {
            if self.sink.is_cut() {
                return;
            }
            self.sink.push(c);
        }
    }

    /// Opens an element. → whether the label is still one: not past the depth that is followed.
    fn open(&mut self, tag: &Tag<'a>) -> bool {
        let mut element = Element { name: tag.name, ..self.here() };
        if tag.is("table") {
            self.sink.end_cell();
            self.has_table = true;
            element.place = Place::BetweenCells;
        } else if tag.is("tr") {
            element.place = Place::BetweenCells;
        } else if tag.is("td") {
            self.sink.end_cell();
            element.place = Place::Cell;
            element.lines = tag.align("balign").unwrap_or_default();
        } else if tag.is("br") {
            self.sink.end(tag.align("align").unwrap_or(element.lines));
        } else if tag.is("img") {
            self.label.pictures = self.label.pictures.saturating_add(1);
        }
        if let Some(port) = tag.value("port") {
            self.label.port(port);
        }
        if tag.closed {
            self.close(element);
            return true;
        }
        self.open.push(element);
        self.open.len() <= MAX_HTML_DEPTH
    }

    /// What the end of `element` ends.
    fn close(&mut self, element: Element<'_>) {
        if ["table", "td"].iter().any(|name| element.name.eq_ignore_ascii_case(name)) {
            self.sink.end_cell();
        }
    }

    /// Reads `piece`. → whether the label is still well formed.
    pub(super) fn piece(&mut self, piece: &Piece<'a>) -> bool {
        match piece {
            Piece::Comment => true,
            Piece::Text(text) => {
                self.text(text);
                true
            }
            Piece::Tag(text) => {
                if let Some(name) = text.strip_prefix('/') {
                    let Some(element) = self.open.pop().filter(|element| element.name.eq_ignore_ascii_case(name.trim_ascii_end())) else {
                        return false;
                    };
                    self.close(element);
                    return true;
                }
                tag(text).is_some_and(|tag| self.open(&tag))
            }
        }
    }
}

/// The tag `text` is, `None` when it is not well formed: a name, then attributes with a quoted value each.
fn tag(text: &str) -> Option<Tag<'_>> {
    let (text, closed) = text.strip_suffix('/').map_or((text, false), |text| (text, true));
    let (name, mut rest) = text.split_at(name_length(text));
    if name.is_empty() {
        return None;
    }
    let mut attributes = Vec::new();
    loop {
        let trimmed = rest.trim_ascii_start();
        if trimmed.is_empty() {
            return Some(Tag { name, attributes, closed });
        }
        if trimmed.len() == rest.len() {
            return None;
        }
        let (key, after) = trimmed.split_at(name_length(trimmed));
        let value = after.trim_ascii_start().strip_prefix('=')?.trim_ascii_start();
        let mark = value.chars().next().filter(|c| !key.is_empty() && matches!(c, '"' | '\''))?;
        let (value, after) = value.get(1..)?.split_once(mark)?;
        attributes.push((key, value));
        rest = after;
    }
}

fn name_length(text: &str) -> usize {
    text.find(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '-' | ':' | '.'))).unwrap_or(text.len())
}
