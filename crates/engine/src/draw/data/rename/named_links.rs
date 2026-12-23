//! The links of a drawing that name a shape of a page by its name: found in one walk of the drawing, and kept by the page and the name they hold.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use diacraft_doc::{CellAddr, CellEdit, Document, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, Row, RowKey, ShapeList, SheetRef};

use super::{counts, holder_of};
use crate::draw::change_ids;
use crate::draw::link_page_ref::sub_address_edit;
use crate::draw::links::page_in;
use crate::draw::{Problem, write_cells};

/// A link of this drawing that names a shape of a page by a name: the cell that holds it.
struct Link {
    sheet: SheetRef,
    row: Arc<str>,
    address: String,
    /// The page the link names.
    page: u32,
    /// The page's name as the link writes it.
    page_name: String,
    /// The text after the slash: the shape's name.
    text: String,
}

/// The links of a drawing that name a shape by a name, and those that a rename asked for.
pub(super) struct NamedLinks {
    /// Every one, in the order of the walk.
    links: Vec<Link>,
    /// Those of each page by the name they hold, until a rename asks for that name.
    unasked: HashMap<u32, HashMap<String, Vec<usize>>>,
    /// Those a rename asked for, each with the shape it reached before the renames, in the order of the walk.
    asked: BTreeMap<usize, u32>,
    /// Which shape each name of a page reached before the renames, for the pages a rename asked for.
    before: HashMap<u32, FirstNames>,
}

/// The shape each name of a page reaches.
type FirstNames = HashMap<Arc<str>, u32>;

impl NamedLinks {
    /// Looks at every sheet of `doc` once.
    pub(super) fn of(doc: &Document) -> Result<NamedLinks, Problem> {
        let mut found = NamedLinks { links: Vec::new(), unasked: HashMap::new(), asked: BTreeMap::new(), before: HashMap::new() };
        let owners: Vec<u32> = doc.pages.iter().map(|p| p.id).collect();
        for on in owners {
            change_ids::walk(doc, on, |path, sheet| {
                counts::link_read();
                let holder = holder_of(on, path);
                let section = sheet.sections.iter().find(|s| s.name.as_str() == "Hyperlink" && s.ix.is_none() && !s.del);
                for row in section.into_iter().flat_map(|s| s.rows.iter()).filter(|row| !row.del) {
                    let Some((row_name, address, page, page_name, text)) = local_link(doc, row) else { continue };
                    if text.starts_with("Sheet.") {
                        continue;
                    }
                    found.unasked.entry(page).or_default().entry(text.to_owned()).or_default().push(found.links.len());
                    found.links.push(Link {
                        sheet: holder.clone(),
                        row: row_name,
                        address: address.to_owned(),
                        page,
                        page_name: page_name.to_owned(),
                        text: text.to_owned(),
                    });
                }
                None
            })?;
        }
        Ok(found)
    }

    /// Notes the links that name a shape of page `page` by one of `names`, with the shape each reaches in `doc`, the drawing as it is before the renames.
    pub(super) fn ask(&mut self, doc: &Document, page: u32, names: &[&str]) {
        for &name in names {
            let Some(found) = self.unasked.get_mut(&page).and_then(|by_name| by_name.remove(name)) else { continue };
            let first = self.before.entry(page).or_insert_with(|| first_names(doc, page));
            if let Some(&reached) = first.get(name) {
                self.asked.extend(found.into_iter().map(|at| (at, reached)));
            }
        }
    }

    /// Writes `Sheet.<ID>` for the shape into each link that the renames would leave on another shape, or on none; `doc` holds the new names. → the cells that were written as formulas.
    pub(super) fn rewrite(&self, doc: &mut Document) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
        let mut now: HashMap<u32, FirstNames> = HashMap::new();
        let mut writes: Vec<(SheetRef, CellAddr, CellEdit)> = Vec::new();
        let mut formulas = Vec::new();
        for (&at, &reached) in &self.asked {
            let Some(link) = self.links.get(at) else { continue };
            let found = now.entry(link.page).or_insert_with(|| first_names(doc, link.page)).get(link.text.as_str()).copied();
            if found != Some(reached) {
                let sub = format!("{}/Sheet.{reached}", link.page_name);
                let addr = CellAddr::in_row("Hyperlink", None, RowKey::name(&link.row), "SubAddress");
                let edit = sub_address_edit(doc, &link.address, &sub);
                if matches!(edit, CellEdit::Formula { .. }) {
                    formulas.push((link.sheet.clone(), addr.clone()));
                }
                writes.push((link.sheet.clone(), addr, edit));
            }
        }
        if !writes.is_empty() {
            write_cells(doc, writes)?;
        }
        Ok(formulas)
    }
}

/// The shape of page `page` that each name reaches, as a link finds it: the first shape, in one walk of the page, that holds it as its `Name` or its `NameU`.
fn first_names(doc: &Document, page: u32) -> FirstNames {
    let mut found = FirstNames::new();
    let Some(top) = doc.shapes_of(Owner::Page(page)) else { return found };
    let mut stack: Vec<(&ShapeList, usize)> = vec![(top, 0)];
    let mut seen = 0usize;
    while let Some(frame) = stack.last_mut() {
        let (list, at) = *frame;
        let Some(shape) = list.get(at) else {
            stack.pop();
            continue;
        };
        frame.1 = at.saturating_add(1);
        seen += 1;
        if seen > MAX_SHAPES_PER_PAGE {
            break;
        }
        counts::link_read();
        if !shape.del {
            for name in [shape.name.as_ref(), shape.name_u.as_ref()].into_iter().flatten() {
                found.entry(Arc::clone(name)).or_insert(shape.id);
            }
        }
        if stack.len() < MAX_SHAPE_DEPTH {
            stack.push((&shape.children, 0));
        }
    }
    found
}

/// A link of this drawing that names a shape: its row's name, its address, the page, the page's name as written and the text after the slash.
fn local_link<'r>(doc: &Document, row: &'r Row) -> Option<(Arc<str>, &'r str, u32, &'r str, &'r str)> {
    let text = |cell: &str| row.cells.get(cell).and_then(|c| c.value.as_ref()).map(diacraft_doc::Value::text);
    let address = text("Address").unwrap_or_default();
    if !address.trim().is_empty() {
        return None;
    }
    let named = page_in(doc, text("SubAddress")?.trim())?;
    Some((Arc::clone(row.name.as_ref()?), address, named.page, named.name, named.shape?))
}
