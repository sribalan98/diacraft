//! A shape's text: its characters, the markers that name the rows its runs take, and its fields.

mod made;
mod marker;

use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{Text, TextPart};
use diacraft_sheetxml::model::cost::push_bytes;
use diacraft_sheetxml::price::{arc_str, block};

use crate::error::Error;
use crate::ns::Scope;
use crate::reader::Reader;
use crate::report::{ELEMENT_UNKNOWN, TEXT_CUT, TEXT_MARKER_INVALID};
use crate::sheet::SheetRows;
use crate::values::{text_of, whole};

use made::Made;
use marker::Marker;

/// The rows a text's markers may name: its shape's own, and those of the master's shape it stands for.
#[derive(Clone, Copy)]
pub(crate) struct TextRows<'r> {
    pub own: &'r SheetRows,
    pub master: Option<&'r SheetRows>,
}

impl TextRows<'_> {
    /// Whether the shape has the row `ix`. Row 0 is always there: a style gives it.
    fn has(&self, marker: Marker, ix: u32) -> bool {
        ix == 0 || [Some(self.own), self.master].into_iter().flatten().any(|rows| marker.rows(rows).binary_search(&ix).is_ok())
    }

    /// The row that text takes where no marker, or a wrong one, names any: the first of the shape's own.
    fn first(&self, marker: Marker) -> u32 {
        marker.rows(self.own).first().copied().unwrap_or(0)
    }

    fn has_field(&self, ix: u32) -> bool {
        [Some(self.own), self.master].into_iter().flatten().any(|rows| rows.field.binary_search(&ix).is_ok())
    }
}

impl Reader<'_> {
    /// Reads `el`, the `Text` of the shape called `owner`.
    pub(crate) fn text(&mut self, el: &El, sc: &Scope, rows: TextRows<'_>, owner: &str) -> Result<Text, Error> {
        self.sheets.take_bytes(block(std::mem::size_of::<Text>().saturating_add(16)))?;
        let mut made = Made { parts: Vec::new(), run: String::new(), characters: 0, most: self.limits.text, at_start: true, cut: false };
        // With no marker the model takes row 0, and the format the first row there is.
        for marker in [Marker::Character, Marker::Paragraph, Marker::Tabs] {
            if rows.first(marker) != 0 {
                self.part(&mut made, marker.part(rows.first(marker)))?;
            }
        }
        for node in &el.children {
            match node {
                Node::Text(text) | Node::CData(text) => made.add(text),
                Node::Comment(_) | Node::Pi { .. } => {}
                Node::El(child) => {
                    let Some((_, _)) = self.known(sc, child)? else { continue };
                    if let Some(marker) = Marker::of(child.local()) {
                        self.marker(&mut made, child, marker, rows)?;
                    } else if child.is("fld") {
                        self.field(&mut made, child, rows)?;
                    } else {
                        self.notes.note(ELEMENT_UNKNOWN, child.local());
                    }
                }
            }
        }
        self.end_run(&mut made)?;
        if made.cut {
            self.notes.note(TEXT_CUT, owner);
        }
        made.parts.shrink_to_fit();
        Ok(Text { parts: made.parts, ..Text::default() })
    }

    fn marker(&mut self, made: &mut Made, el: &El, marker: Marker, rows: TextRows<'_>) -> Result<(), Error> {
        // A paragraph's marker, and a tab's, count at the start of a paragraph only.
        if marker != Marker::Character && !made.at_start {
            return Ok(());
        }
        let written = el.attr("IX").unwrap_or_default();
        let ix = match whole(written).filter(|ix| rows.has(marker, *ix)) {
            Some(ix) => ix,
            None => {
                self.notes.note(TEXT_MARKER_INVALID, &case(el.local(), written));
                rows.first(marker)
            }
        };
        self.part(made, marker.part(ix))
    }

    /// A field: the row it names, and the text it shows. One that names no row is the text alone, since the first row would be another field.
    fn field(&mut self, made: &mut Made, el: &El, rows: TextRows<'_>) -> Result<(), Error> {
        let shown = text_of(el);
        let written = el.attr("IX").unwrap_or_default();
        let Some(ix) = whole(written).filter(|ix| rows.has_field(*ix)) else {
            self.notes.note(TEXT_MARKER_INVALID, &case(el.local(), written));
            made.add(&shown);
            return Ok(());
        };
        self.end_run(made)?;
        made.add(&shown);
        let text = std::mem::take(&mut made.run);
        self.sheets.take_bytes(arc_str(text.len()))?;
        // Text after a field is in the paragraph the field is in.
        made.at_start = false;
        self.part(made, TextPart::Fld { ix, text: Arc::from(text) })
    }

    /// Puts `part` after the characters so far.
    fn part(&mut self, made: &mut Made, part: TextPart) -> Result<(), Error> {
        self.end_run(made)?;
        self.sheets.take_items(1)?;
        self.sheets.take_bytes(push_bytes(made.parts.len(), std::mem::size_of::<TextPart>()))?;
        made.parts.push(part);
        Ok(())
    }

    fn end_run(&mut self, made: &mut Made) -> Result<(), Error> {
        if made.run.is_empty() {
            return Ok(());
        }
        let run = std::mem::take(&mut made.run);
        self.sheets.take_items(1)?;
        self.sheets.take_bytes(push_bytes(made.parts.len(), std::mem::size_of::<TextPart>()).saturating_add(arc_str(run.len())))?;
        made.parts.push(TextPart::Chars(Arc::from(run)));
        Ok(())
    }
}

/// What the summary calls a marker: `cp IX=5`.
fn case(local: &str, ix: &str) -> String {
    let ix: String = ix.chars().take(16).collect();
    format!("{local} IX={ix}")
}
