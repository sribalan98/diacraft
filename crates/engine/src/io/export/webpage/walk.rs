//! What the walk of a page reads with: the drawing, the one resolver, the pages that are in the file and whether the tables are wanted.

use super::{Gathered, MAX_NAME_CHARS, Namer};
use crate::draw::links::{self, Link, Target};
use crate::draw::shapedata;
use diacraft_doc::{Document, Resolver, Shape, ShapeRef, SheetRef};
use diacraft_svg::{DataRow, DataValue, PageLink};
use std::collections::HashSet;

/// The most rows the data tables of one file hold in all.
pub const MAX_DATA_ROWS: usize = 100_000;

/// The most bytes of text the rows of the data tables hold in all (what is read of the drawing, before it is escaped): past it a row is left out and counted, as past
/// [`MAX_DATA_ROWS`]. The file itself is held to its own cap as well.
pub const MAX_DATA_BYTES: usize = 64 * 1024 * 1024;

/// What the walk of a page reads with: the drawing, the one resolver, the pages that are in the file and whether the tables are wanted.
pub(super) struct Walk<'a, 'd> {
    pub(super) doc: &'a Document,
    pub(super) res: &'a Resolver<'d>,
    pub(super) in_file: &'a HashSet<u32>,
    pub(super) details: bool,
}

impl Walk<'_, '_> {
    /// One shape: its default link, its other links and its shape data.
    pub(super) fn shape(&self, page: u32, at: &ShapeRef, shape: &Shape, gathered: &mut Gathered, rows: &mut Vec<DataRow>) {
        let mut namer = Namer { res: self.res, at, shape, named: None };
        self.links(page, at, shape.id, &mut namer, gathered, rows);
        if self.details {
            self.data(at, &mut namer, gathered, rows);
        }
    }

    /// The links of one shape: the default one wraps its drawing, the others are rows of its table, and what is not written is counted.
    pub(super) fn links(&self, page: u32, at: &ShapeRef, id: u32, namer: &mut Namer<'_, '_>, gathered: &mut Gathered, rows: &mut Vec<DataRow>) {
        let found = match links::read_links_with(self.doc, self.res, at) {
            Ok(found) => found,
            // A shape whose links cannot be read (too many rows, too much text) is one link that could not be written.
            Err(_) => {
                gathered.refused = gathered.refused.saturating_add(1);
                return;
            }
        };
        let default = default_link(&found);
        for (i, link) in found.iter().enumerate() {
            let is_default = Some(i) == default;
            // A link a person cannot reach (hidden in the shape's menu) and that is not the shape's own is not listed.
            if !is_default && link.invisible {
                continue;
            }
            let Some((made, anchor)) = checked(self.doc, link, self.in_file) else {
                gathered.refused = gathered.refused.saturating_add(1);
                continue;
            };
            // A link counts as written when the file holds it: a shape's own link always, and another link when its row is in the table (the tables may be off, or full).
            let written = if is_default {
                gathered.links.set_link(page, id, made);
                true
            } else if self.details {
                let said = if link.description.trim().is_empty() { link.address.trim().to_owned() } else { link.description.trim().to_owned() };
                let said = if said.is_empty() { made.href.clone() } else { said };
                let value = DataValue::Link { text: crate::text::shown(&said, MAX_NAME_CHARS), href: made.href, new_window: made.new_window };
                push_row(gathered, rows, DataRow { shape: namer.get(), label: "Link".to_owned(), value })
            } else {
                false
            };
            if written {
                gathered.written = gathered.written.saturating_add(1);
                if let Some((anchor_page, anchor_shape)) = anchor {
                    gathered.links.add_anchor(anchor_page, anchor_shape);
                }
            }
        }
    }

    /// The rows of the shape's data that are shown.
    fn data(&self, at: &ShapeRef, namer: &mut Namer<'_, '_>, gathered: &mut Gathered, rows: &mut Vec<DataRow>) {
        let Ok(listed) = shapedata::read_sheet_with(self.doc, self.res, &SheetRef::Shape(at.clone())) else {
            // Data that cannot be read (more fields or text than a shape may have) is left out of the table, and counted as a row that had no room: never left out in silence.
            gathered.left_out = gathered.left_out.saturating_add(1);
            return;
        };
        for field in listed.fields.iter().filter(|f| !f.invisible) {
            let label = if field.label.trim().is_empty() { field.row.clone() } else { field.label.clone() };
            push_row(gathered, rows, DataRow { shape: namer.get(), label, value: DataValue::Text(field.shown.clone()) });
        }
    }
}

/// Adds a row, or counts it left out when the tables are full: whether it was added.
fn push_row(gathered: &mut Gathered, rows: &mut Vec<DataRow>, row: DataRow) -> bool {
    let text = match &row.value {
        DataValue::Text(text) => text.len(),
        DataValue::Link { text, href, .. } => text.len().saturating_add(href.len()),
    };
    let size = row.shape.len().saturating_add(row.label.len()).saturating_add(text);
    if gathered.rows >= MAX_DATA_ROWS || gathered.bytes.saturating_add(size) > MAX_DATA_BYTES {
        gathered.left_out = gathered.left_out.saturating_add(1);
        return false;
    }
    gathered.rows += 1;
    gathered.bytes = gathered.bytes.saturating_add(size);
    rows.push(row);
    true
}

/// The link a shape's drawing carries: the one marked `Default`, else the first by `SortKey` and then by order among those that are not hidden, else the first.
fn default_link(found: &[Link]) -> Option<usize> {
    found.iter().position(|l| l.default).or_else(|| links::menu_order(found).first().copied()).or_else(|| (!found.is_empty()).then_some(0))
}

/// What a link is written as, or `None` when it is not written, and the shape it points at, when it points at one.
fn checked(doc: &Document, link: &Link, in_file: &HashSet<u32>) -> Option<(PageLink, Option<(u32, u32)>)> {
    let title: String = link.description.trim().chars().take(MAX_NAME_CHARS).collect();
    match links::resolve(doc, link).ok()? {
        Target::Web { url } | Target::Mail { url } => {
            // The window's last look at an address, as a click gives it: written as a follow writes it.
            links::check_opening(&url).ok()?;
            Some((PageLink { href: url, title, new_window: link.new_window }, None))
        }
        Target::Page { page } => in_file.contains(&page).then(|| (PageLink { href: format!("#page-{page}"), title, new_window: false }, None)),
        Target::Shape { page, shape } => {
            in_file.contains(&page).then(|| (PageLink { href: format!("#shape-{page}-{shape}"), title, new_window: false }, Some((page, shape))))
        }
    }
}
