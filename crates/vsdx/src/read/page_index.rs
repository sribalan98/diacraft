//! The rows of the pages index: their attributes and children.

use std::collections::HashSet;
use std::mem::size_of;
use std::sync::Arc;

use diacraft_doc::{Kept, Page};
use diacraft_opc::xml::{El, Node};
use diacraft_sheetxml::model::cost::push_bytes;
use diacraft_sheetxml::price::{self, arc_str};

use crate::error::{LimitKind, VsdxError};
use crate::ns::{Scope, ScopeExt, VIS, rel_type};
use crate::passthrough::{read_flag, read_u32};
use crate::read::index_part::IndexPart;
use crate::read::part_open::OpenedPart;
use crate::read::reader::Reader;

type PageRows = (Vec<Arc<Page>>, HashSet<u32>, Vec<usize>);

impl Reader<'_> {
    /// The child loop of the pages index: every `Page` row read and its part parsed, with the rows that are no page kept in place.
    pub(super) fn page_row(&mut self, index: &mut IndexPart) -> Result<PageRows, VsdxError> {
        let IndexPart { part, opened, rels, derived, .. } = index;
        let OpenedPart { root, sc, kept, .. } = opened;
        let mut pages: Vec<Arc<Page>> = Vec::new();
        let mut ids: HashSet<u32> = HashSet::new();
        let mut shapes_per_page = Vec::new();
        for node in &root.children {
            let Node::El(child) = node else {
                self.pass_other(&mut kept.kept, pages.len(), node)?;
                continue;
            };
            let csc = sc.enter(child);
            if !csc.is(child, "Page") {
                self.pass_element(&mut kept.kept, pages.len(), child)?;
                continue;
            }
            if pages.len() >= self.caps.pages {
                return Err(VsdxError::Limit { kind: LimitKind::Pages, max: self.caps.pages as u64 });
            }
            let Some(mut page) = self.read_page_row(child, &csc, part)? else {
                self.pass_element(&mut kept.kept, pages.len(), child)?;
                continue;
            };
            if !ids.insert(page.id) {
                self.notes.warn("duplicate_page_id", || format!("two pages have ID {}; the first is the one found", page.id));
            }
            let mut count = 0;
            match page.rel_id.clone().as_deref() {
                // A page row with no part is a page with a sheet and no shapes.
                None => {}
                Some(id) => {
                    if let Some((target, whole)) = self.row_part(rels, id, &rel_type(VIS, "page"), "page", page.id, part)
                        && let Some(parsed) = self.parse_content_part(&target, false, page.id)?
                    {
                        page.shapes = parsed.shapes.clone();
                        page.connects = parsed.connects.clone();
                        count = parsed.shape_count.saturating_sub(parsed.markers);
                        // The part was read as this page's: its name is the page's, and the row is the page's too when it says no more than the page's fields do.
                        self.take_bytes(arc_str(target.len()))?;
                        page.part_name = Some(Arc::from(target.as_str()));
                        if whole {
                            self.derive(derived, id)?;
                        }
                        self.attach_rest(&mut page.ext, &parsed.ext)?;
                    }
                }
            }
            self.take_bytes(push_bytes(pages.len(), price::POINTER_BYTES).saturating_add(push_bytes(shapes_per_page.len(), size_of::<usize>())))?;
            shapes_per_page.push(count);
            self.pages_read += 1;
            pages.push(Arc::new(page));
        }
        Ok((pages, ids, shapes_per_page))
    }

    /// The background check of the pages and the shapes-per-page figures written to the report.
    pub(super) fn page_figures(&mut self, pages: &[Arc<Page>], ids: &HashSet<u32>, shapes_per_page: Vec<usize>) {
        for page in pages {
            if let Some(back) = page.back_page
                && !ids.contains(&back)
            {
                self.notes.warn("back_page_not_found", || format!("page {} names background page {back}, which the document does not have", page.id));
            }
        }
        self.notes.report.stats.max_shapes_in_a_page = shapes_per_page.iter().copied().max().unwrap_or(0);
        self.notes.report.stats.shapes_per_page = shapes_per_page;
    }

    /// The children of a `Page` row: its `PageSheet`, its `Rel` and what it keeps.
    pub(super) fn page_children(&mut self, el: &El, sc: &Scope, part: &str, page: &mut Page) -> Result<(), VsdxError> {
        let mut sheet_seen = false;
        let mut typed = 0usize;
        for node in &el.children {
            let Node::El(child) = node else {
                self.pass_other(&mut page.passthrough, typed, node)?;
                continue;
            };
            let csc = sc.enter(child);
            let ours = csc.ns_of(child).is_ours();
            let taken = if ours && child.is("PageSheet") && !sheet_seen {
                sheet_seen = true;
                page.sheet = Arc::new(self.read_sheet_only(child, &csc, part)?);
                true
            } else if ours && child.is("Rel") && page.rel_id.is_none() && csc.rel_id(child).is_some() {
                page.rel_id = csc.rel_id(child).map(Arc::from);
                self.take_bytes(arc_str(page.rel_id.as_deref().map_or(0, str::len)))?;
                let rest = self.hold_rel(child, &csc)?;
                self.put_rest(&mut page.ext, "Rel", rest)?;
                true
            } else {
                false
            };
            if taken {
                typed += 1;
            } else {
                self.pass_element(&mut page.passthrough, typed, child)?;
            }
        }
        if !sheet_seen {
            self.put_mark(&mut page.ext, "NoPageSheet", Kept::default())?;
        }
        Ok(())
    }
}

/// The attributes of a `Page` row, and whether it has an `ID` and a `Name`.
pub(super) fn page_attrs(el: &El, page: &mut Page) -> (bool, bool) {
    let mut has_id = false;
    let mut has_name = false;
    for (k, v) in &el.attrs {
        match k.as_str() {
            "ID" => {
                let (id, needs_raw) = read_u32(v);
                if let Some(id) = id {
                    has_id = true;
                    page.id = id;
                    if needs_raw {
                        page.raw.push(k, v);
                    }
                }
            }
            "Name" => {
                has_name = true;
                page.name = Arc::from(v.as_str());
            }
            "NameU" => page.name_u = Some(Arc::from(v.as_str())),
            "Background" => {
                let (flag, needs_raw) = read_flag(v);
                page.background = flag;
                if needs_raw {
                    page.raw.push(k, v);
                }
            }
            "BackPage" => {
                let (back, needs_raw) = read_u32(v);
                page.back_page = back;
                if needs_raw {
                    page.raw.push(k, v);
                }
            }
            _ => page.raw.push(k, v),
        }
    }
    (has_id, has_name)
}
