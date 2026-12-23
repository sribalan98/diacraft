//! The layer a new shape is written on: `draw:layer` names the layer the shape is on, and `layout` only a shape on none
//! (`draw:layer`).
//!
//! The reader resolves a name against the layer set of **the markup** (the page's own, else the document's), as the first row of that name,
//! and LibreOffice's five layers are no rows. The model's rows may be others: a layer an earlier save renamed rides in the document file while
//! `styles.xml` holds the old name, and a page the save adds has the document's set in its markup and the model's rows in the document file. A name
//! written from the model's rows alone could then name no layer of the markup, or another row of it, when the file is opened again, with nothing in
//! tier 2 and no read-back to say so; [`PageLayers::of_shape`] writes a name only where the markup's row has it. The maps are built only for a page
//! that gains a shape, charged to the memory a save may hold before they are made ([`PageLayers::of`]).
mod new_layer;
mod rows;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, RawAttrs, Section, SectionKey, Sheet};

use crate::read::document::layers::PRODUCER_LAYERS;
use crate::read::values::names::Ns;
use crate::write::{WriteError, WriteWork};
use crate::write::{markup, splice, splice::has_bad_char};
pub(crate) use new_layer::NewLayer;
use rows::Rows;

/// The layer of a shape that is on none.
pub(crate) const DEFAULT_LAYER: &str = "layout";

/// What a row of a map holds besides its name's bytes: the entry of each map it is in, the string's header and the key's.
const ROW_BYTES: u64 = 96;

/// The words of a save refused for the memory the layers it adds would hold.
const WORDS_HELD: &str = "memory for the layers a save adds to the layer set";

/// The layer a new shape is written on, and the row the reader reads that name as.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Layer {
    /// The `draw:layer` written.
    pub name: String,
    /// The row of the page's `Layer` section that reads back as the shape's `LayerMember` (`None`: the reader gives the shape none).
    pub row: Option<u32>,
}

/// The layers of one page: the markup's, which a name is resolved against, and the model's, which `LayerMember` numbers.
#[derive(Clone, Debug, Default)]
pub(crate) struct PageLayers {
    markup: Rows,
    model: Rows,
}

/// A layer row's `Visible`, `Print` and `Lock`.
pub(crate) type Flags = (bool, bool, bool);

impl PageLayers {
    /// The layers of a page that gains a shape: `markup` is the `Layer` section the file's own markup gives it (`None` for a layer set with no row), `model` the sheet of
    /// the page as the model has it, and `added` the layers the save adds to the document's layer set when the page reads that set (none for a page with a set of
    /// its own): they are the rows after the markup's, in their order, as the reader numbers them, and a new shape on one of them is written on it.
    pub(crate) fn of(markup: Option<&Section>, model: &Sheet, added: &[NewLayer], work: &mut WriteWork) -> Result<PageLayers, WriteError> {
        let model_rows = model.section(&SectionKey::new("Layer", None)).map(|s| &**s);
        let count = markup.map_or(0, |section| section.rows.len());
        let mut markup = Rows::of(markup, work)?;
        if !added.is_empty() {
            let held = added.iter().fold(0u64, |sum, l| sum.saturating_add(ROW_BYTES).saturating_add(2 * l.name.len() as u64));
            let cap = work.memory_cap;
            work.memory_room = work.memory_room.checked_sub(held).ok_or(WriteError::Limit { what: "memory for the layers of a page", max: cap })?;
            // The reader numbers the rows of a set from 0, in order, LibreOffice's five left out: the markup's rows are 0 to its count less one.
            let mut next = u32::try_from(count).unwrap_or(u32::MAX);
            for layer in added {
                work.order_steps = work.order_steps.saturating_add(1);
                markup.by_ix.entry(next).or_insert_with(|| layer.name.clone());
                markup.first.entry(layer.name.clone()).or_insert(next);
                next = next.saturating_add(1);
            }
        }
        Ok(PageLayers { markup, model: Rows::of(model_rows, work)? })
    }

    /// The row of the page's `Layer` section that the reader gives the layer `name` as the file wrote it: the markup's first row of that name (none for a layer of LibreOffice's, which no row
    /// stands for). **A shape of the file keeps the layer it named**, and the cell it is read back with is this row.
    pub(crate) fn row_named(&self, name: &str) -> Option<u32> {
        self.markup.first.get(name).copied()
    }

    /// The layer the new shape whose own sheet is `sheet` is written on. The first number of its `LayerMember` ("a shape's first layer in
    /// `LayerMember` becomes its `draw:layer`"; the layers are separated by `;`) names a row of **the model's** page, and the name is written **only
    /// when that row of the markup's set has the same name**. The row the reader then gives back is the first of that name in the markup's set
    /// ([`Layer::row`]), so the cell is not carried as tier 2 when it is the model's, and is when it is not (another membership, a name that is the
    /// first of an earlier row). A shape with no `LayerMember`, one whose first number is no row of the model's page, one whose row's name the
    /// markup's row does not have (nor any row, for a page whose markup has no layer set), and one whose name cannot be written as an attribute are
    /// written on `layout` and carry the cell, as a shape on no layer is.
    pub(crate) fn of_shape(&self, sheet: &Sheet) -> Layer {
        let layout = Layer { name: DEFAULT_LAYER.to_owned(), row: None };
        let Some(text) = sheet.cell("LayerMember").and_then(|c| c.value.as_ref()).map(|v| v.text()) else { return layout };
        let Some(ix) = text.split(';').next().and_then(|first| first.trim().parse::<u32>().ok()) else { return layout };
        let Some(name) = self.model.by_ix.get(&ix).filter(|n| !n.is_empty() && !has_bad_char(n) && !n.contains('\r')) else { return layout };
        // The reader resolves the name against the markup's set: a row of it that has another name (or none) is not the layer the model means.
        if self.markup.by_ix.get(&ix) != Some(name) {
            return layout;
        }
        Layer { name: name.clone(), row: self.markup.first.get(name).copied() }
    }
}

impl super::frame::Editor<'_, '_> {
    /// The `draw:layer` a shape read from a file is written with, and the row of the page's `Layer` section its name reads as; `read` is what the file wrote. A shape of the file keeps that
    /// name, but **one put on a layer the file's own layer set does not declare**, which the model writer's save declares, takes that layer's.
    pub(in crate::write) fn read_layer(
        &mut self,
        read: Option<&str>,
        sheet: &Sheet,
        page: &PageLayers,
    ) -> Result<(Option<String>, Option<u32>), WriteError> {
        if self.work.model_path {
            let now = page.of_shape(sheet);
            if now.row.is_some() && read != Some(now.name.as_str()) {
                if self.declared_layers.is_none() {
                    self.declared_layers = Some(declared_names(self.doc, self.work)?);
                }
                if !self.declared_layers.as_ref().is_some_and(|names| names.contains(&now.name)) {
                    return Ok((Some(now.name), now.row));
                }
            }
        }
        Ok((read.map(str::to_owned), read.and_then(|name| page.row_named(name))))
    }

    /// Writes the new flags of `layers`, layers the document's layer set declares whose `Visible`, `Print` or `Lock` the model changed (the
    /// layer's `draw:display` and `draw:protected` regenerated), on the first `draw:layer` of each name among `tags` (the set's layers the reader makes rows of, in order): an
    /// attribute that is there is written in its place, and one that is not is added only when it says other than its default (`always`, `false`). An attribute that already
    /// says what the flags are keeps its bytes. Each write is charged as the splice charges one; a name the set does not have is passed over.
    pub(crate) fn reflag_layers(&mut self, tags: &[markup::scan::LayerTag], layers: &[NewLayer]) -> Result<(), WriteError> {
        if layers.is_empty() {
            return Ok(());
        }
        let mut first: HashMap<&str, &markup::scan::LayerTag> = HashMap::new();
        for tag in tags {
            self.work.charge_steps(1)?;
            first.entry(tag.name.as_str()).or_insert(tag);
        }
        for layer in layers {
            self.work.charge_steps(1)?;
            let Some(tag) = first.get(layer.name.as_str()) else { continue };
            let bytes = self.bytes;
            let mut edit = splice::attrs::TagEdit::untracked(bytes, tag.open, tag.scope, self.work)?;
            let word = layer.display().unwrap_or("always");
            match edit.find(&mut self.scopes, Ns::Draw, "display", self.work) {
                // What the word says, as the reader reads it (one rule for both).
                Some(at) if crate::read::document::layers::display_flags(&edit.read_text(at)) == (layer.visible, layer.print) => {}
                Some(at) => {
                    self.work.charge_attribute(self.limits)?;
                    edit.set(&mut self.splicer, at, word)?;
                }
                None if layer.display().is_some() => {
                    self.work.charge_attribute(self.limits)?;
                    edit.add(&mut self.splicer, &mut self.scopes, self.work, Ns::Draw, "display", word)?;
                }
                None => {}
            }
            let protected = if layer.protected { "true" } else { "false" };
            match edit.find(&mut self.scopes, Ns::Draw, "protected", self.work) {
                Some(at) if crate::read::values::units::boolean(&edit.read_text(at)).unwrap_or(false) == layer.protected => {}
                Some(at) => {
                    self.work.charge_attribute(self.limits)?;
                    edit.set(&mut self.splicer, at, protected)?;
                }
                None if layer.protected => {
                    self.work.charge_attribute(self.limits)?;
                    edit.add(&mut self.splicer, &mut self.scopes, self.work, Ns::Draw, "protected", protected)?;
                }
                None => {}
            }
        }
        Ok(())
    }

    /// Declares the layers `layers` that the save adds ("a new layer appends a `draw:layer`"): at the end of the
    /// document's layer set (`set`, the first `draw:layer-set` of `office:master-styles`), or in a layer set made the first child of `office:master-styles` (`masters`) for a part
    /// that has none, as the model writer gives one (`model/layer_set.rs`). Each is written under the prefix the place binds to ODF's drawing namespace, or under one of its own
    /// declared on it. Each attribute is charged as the splice charges one. A part with no `office:master-styles` is refused in words: the layer would be lost to another program.
    pub(crate) fn put_layers(
        &mut self,
        masters: Option<&markup::scan::CommonStyles>,
        set: Option<&markup::scan::CommonStyles>,
        layers: &[NewLayer],
    ) -> Result<(), WriteError> {
        if layers.is_empty() {
            return Ok(());
        }
        let Some(scope) = set.or(masters).map(|held| held.scope) else {
            return Err(WriteError::Unsupported("a new layer in a styles.xml with no office:master-styles to declare it in"));
        };
        let (draw, declare) = match self.scopes.prefix_for(scope, markup::scan::DRAW_URI, self.work) {
            Some(prefix) => (prefix, String::new()),
            None => {
                let fresh = self.scopes.fresh_prefix("draw", self.work);
                let declare = format!(" xmlns:{fresh}=\"{}\"", markup::scan::DRAW_URI);
                (fresh, declare)
            }
        };
        // The declaration goes on each new layer of the file's set, whose own tag is not written, and on the set when the save makes one.
        let on_each = if set.is_some() { declare.as_str() } else { "" };
        let made_set = (format!("<{draw}:layer-set{declare}>"), format!("</{draw}:layer-set>"));
        match (set, masters) {
            // An empty element (`<draw:layer-set/>`, whose last two bytes are `/>`) is written whole with the layers in it.
            (Some(set), _) if set.empty => {
                let text = layers_text(&draw, on_each, (">", &format!("</{}>", set.qname)), layers, self.work, self.limits)?;
                self.splicer.replace(set.open.1.saturating_sub(2), set.open.1, text);
            }
            (Some(set), _) => {
                let text = layers_text(&draw, on_each, ("", ""), layers, self.work, self.limits)?;
                self.splicer.insert(set.close_start, text);
            }
            (None, Some(masters)) if masters.empty => {
                let (head, tail) = (format!(">{}", made_set.0), format!("{}</{}>", made_set.1, masters.qname));
                let text = layers_text(&draw, on_each, (&head, &tail), layers, self.work, self.limits)?;
                self.splicer.replace(masters.open.1.saturating_sub(2), masters.open.1, text);
            }
            (None, Some(masters)) => {
                let text = layers_text(&draw, on_each, (&made_set.0, &made_set.1), layers, self.work, self.limits)?;
                self.splicer.insert(masters.open.1, text);
            }
            (None, None) => return Err(WriteError::Unsupported("a new layer in a styles.xml with no office:master-styles to declare it in")),
        }
        Ok(())
    }
}

/// The names the layer set of the file the model was read from declares: each `draw:layer`'s name, an attribute of ODF's drawing namespace by what the layer declares itself,
/// else by what the root of the part it was read from declares. Every layer is charged its attributes, and one step, before it is looked at.
fn declared_names(doc: &Document, work: &mut WriteWork) -> Result<HashSet<String>, WriteError> {
    let Some(odf) = doc.ext.get().map(|data| &data.odf) else { return Ok(HashSet::new()) };
    let root_of = |name: &str| odf.roots.iter().find(|(part, _)| &**part == name).map(|(_, attrs)| attrs);
    let roots: Vec<&RawAttrs> = ["styles.xml", "content.xml"].into_iter().filter_map(root_of).collect();
    let mut declared = HashSet::new();
    for layer in &odf.layers {
        work.charge_steps(layer.attrs.len().saturating_add(1))?;
        for (name, value) in layer.attrs.iter() {
            let Some(prefix) = name.strip_suffix(":name") else { continue };
            let declaration = format!("xmlns:{prefix}");
            let uri = layer.attrs.get(&declaration).or_else(|| roots.iter().find_map(|root| root.get(&declaration)));
            if uri.map_or(prefix == "draw", |uri| uri == markup::scan::DRAW_URI) {
                declared.insert(value.to_owned());
            }
        }
    }
    Ok(declared)
}

/// The layers of the model's pages (their `Layer` sections, `sections`) that the file's markup declares nowhere, each name once (the first page and row that has it decides its
/// flags), in the order the pages and rows give them: not a row with no name, a name that is empty, holds a character the attribute cannot hold, or is one of LibreOffice's five, nor a name of a layer any
/// page of the file reads (`declared`: the document's layer set, and the pages' own). Every row is a step, charged before it is looked at.
pub(crate) fn new_layers(sections: &[&Section], declared: &HashSet<String>, work: &mut WriteWork) -> Result<Vec<NewLayer>, WriteError> {
    let flag = |row: &diacraft_doc::Row, cell: &str, default: bool| {
        row.cells.get(cell).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).map_or(default, |n| n != 0.0)
    };
    let mut out: Vec<NewLayer> = Vec::new();
    let mut seen: HashSet<&str> = HashSet::new();
    for section in sections {
        for row in section.rows.iter() {
            work.charge_steps(1)?;
            let Some(name) = row.cells.get("Name").and_then(|c| c.value.as_ref()).map(|v| v.text()) else { continue };
            if name.is_empty()
                || has_bad_char(name)
                || name.contains('\r')
                || PRODUCER_LAYERS.contains(&name)
                || declared.contains(name)
                || !seen.insert(name)
            {
                continue;
            }
            // The name is copied, and the set probed: charged by its bytes before it is kept.
            work.hold(ROW_BYTES.saturating_add(name.len() as u64), WORDS_HELD)?;
            out.try_reserve(1).map_err(|_| starved(out.len()))?;
            out.push(NewLayer {
                name: name.to_owned(),
                visible: flag(row, "Visible", true),
                print: flag(row, "Print", true),
                protected: flag(row, "Lock", false),
            });
        }
    }
    Ok(out)
}

/// A flag of a `Layer` row: a cell that holds a number is set when it is not 0, and a missing cell reads `default`.
fn flag_of(row: &diacraft_doc::Row, cell: &str, default: bool) -> bool {
    row.cells.get(cell).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).map_or(default, |n| n != 0.0)
}

/// The `Name` of a `Layer` row, when it has one.
fn name_of(row: &diacraft_doc::Row) -> Option<&str> {
    row.cells.get("Name").and_then(|c| c.value.as_ref()).map(|v| v.text())
}

/// The flags of a `Layer` row, a missing cell read as its default.
pub(crate) fn flags_of(row: &diacraft_doc::Row) -> Flags {
    (flag_of(row, "Visible", true), flag_of(row, "Print", true), flag_of(row, "Lock", false))
}

/// **Which of the rows of one layer decides its flags**, `rows` being the first row of its name on each page, in the model's order, as
/// `(now, was)`: the flags the row has, and those it had when the drawing was read. **The row the person changed decides**: the last row whose flags are not what they were (of
/// two pages that both changed it, the later). `None` when no row changed: the layer set keeps what it says, and so the first page that has the layer, whose rows are the set's,
/// still decides.
pub(crate) fn deciding(rows: &[(Flags, Flags)]) -> Option<usize> {
    rows.iter().rposition(|(now, was)| now != was)
}

/// The first row of each name of `section`, each row a step.
fn first_rows<'s>(section: &'s Section, work: &mut WriteWork) -> Result<HashMap<&'s str, &'s diacraft_doc::Row>, WriteError> {
    let mut first: HashMap<&str, &diacraft_doc::Row> = HashMap::new();
    for row in section.rows.iter() {
        work.charge_steps(1)?;
        if let Some(name) = name_of(row) {
            first.entry(name).or_insert(row);
        }
    }
    Ok(first)
}

/// **The layers of a layer set whose flags the model changed** (`draw:display` and `draw:protected` are regenerated
/// from `Visible`, `Print` and `Lock`, merged by name). `pages` are the `Layer` sections of the model's pages that read the set, in the model's order, each
/// with the section the page had when the drawing was read (DiaCraft's data included; `None` for a page the save adds), and `declared` the rows the set gives a page. A name the
/// set declares is decided by [`deciding`]: among the first row of it on each page, the last whose `Visible`, `Print` or `Lock` are not what the
/// page had (a page the save adds, or one that had no row of the name, against the set's), which is in the answer with its flags when they are not what the set says. A layer no
/// page changed is not, whatever a page's rows that ride in DiaCraft's document file say. The rows of a page that then differ from the set ride in DiaCraft's document file, as
/// they did. A name the set does not declare is [`new_layers`]'s (the first page decides it). The answer is in the order the pages first change the layers. The document's set
/// is given every page that reads it, and a page's own set that page alone. Every row is a step, charged before it is looked at, and each name kept is charged by its bytes.
pub(crate) fn reflagged(
    pages: &[(&Section, Option<&Section>)],
    declared: Option<&Section>,
    work: &mut WriteWork,
) -> Result<Vec<NewLayer>, WriteError> {
    let Some(declared) = declared else { return Ok(Vec::new()) };
    let first = first_rows(declared, work)?;
    // For each name the set declares that a page changed: its place in the answer, which holds the flags of the last page that changed it.
    let mut changed: HashMap<&str, usize> = HashMap::new();
    let mut out: Vec<NewLayer> = Vec::new();
    for (section, read) in pages {
        let had = match read {
            Some(read) => first_rows(read, work)?,
            None => HashMap::new(),
        };
        // The first row of each name on this page is the page's row of the layer (the markup's first row of a name is what its `draw:layer` reads as).
        let mut on_page: HashSet<&str> = HashSet::new();
        for row in section.rows.iter() {
            work.charge_steps(1)?;
            let Some(name) = name_of(row) else { continue };
            if !on_page.insert(name) {
                continue;
            }
            let Some(set_row) = first.get(name) else { continue };
            let now = flags_of(row);
            let was = had.get(name).map_or_else(|| flags_of(set_row), |r| flags_of(r));
            if now == was {
                continue;
            }
            let layer = NewLayer { name: String::new(), visible: now.0, print: now.1, protected: now.2 };
            match changed.get(name).and_then(|at| out.get_mut(*at)) {
                // A later page that changed it too decides.
                Some(kept) => *kept = NewLayer { name: std::mem::take(&mut kept.name), ..layer },
                None => {
                    work.hold(ROW_BYTES.saturating_add(name.len() as u64), WORDS_HELD)?;
                    out.try_reserve(1).map_err(|_| starved(out.len()))?;
                    changed.insert(name, out.len());
                    out.push(NewLayer { name: name.to_owned(), ..layer });
                }
            }
        }
    }
    // A layer whose deciding row says what the set says has nothing to write.
    out.retain(|l| first.get(l.name.as_str()).is_none_or(|r| flags_of(r) != (l.visible, l.print, l.protected)));
    Ok(out)
}

/// What a page of the file whose rows are the document's set's reads after a save that declares `added` and writes the flags of `reflagged` (by
/// name): the markup's rows, the first row of each name of `reflagged` with its new `Visible`, `Print` and `Lock` (the save writes them on the first `draw:layer` of that name,
/// which is that row), and then a row for each layer added, as the reader numbers and makes them (`read::layers::layer_row`). `None` stays `None` with nothing added. One pass
/// over the rows, each a step.
fn with_added(
    section: Option<&Arc<Section>>,
    added: &[NewLayer],
    reflagged: &HashMap<&str, &NewLayer>,
    work: &mut WriteWork,
) -> Result<Option<Arc<Section>>, WriteError> {
    if added.is_empty() && reflagged.is_empty() {
        return Ok(section.cloned());
    }
    let mut out = section.map_or_else(|| Section::new("Layer", None), |s| (**s).clone());
    if !reflagged.is_empty() {
        let mut done: HashSet<&str> = HashSet::new();
        for row in out.rows.iter_mut() {
            work.charge_steps(1)?;
            let Some(layer) = name_of(row).and_then(|name| reflagged.get(name)).copied() else { continue };
            if !done.insert(layer.name.as_str()) {
                continue;
            }
            let ix = row.ix.unwrap_or(0);
            *row = Arc::new(crate::read::document::layers::layer_row(ix, &layer.name, layer.visible, layer.print, layer.protected));
        }
    }
    for layer in added {
        let ix = u32::try_from(out.rows.len()).unwrap_or(u32::MAX);
        out.rows.push(Arc::new(crate::read::document::layers::layer_row(ix, &layer.name, layer.visible, layer.print, layer.protected)));
    }
    Ok(Some(Arc::new(out)))
}

/// The native markup of the file as a save that declares `added` in the document's layer set and writes the new flags of `reflagged` on the layers it declares
/// leaves it: every page of the file that reads the document's set (`own` says which do not: a page with a set of its own), and a page the save adds, reads the
/// layers as the save leaves them; a page with a set of its own reads that set with the flags `own_flags` gives it written. DiaCraft's document file is planned
/// against this, so a page whose own rows are not those carries them, and the layer added to one page is not read on the others. The rows are charged by their bytes for each
/// page before they are made.
pub(crate) fn native_with(
    native: &crate::ext::docfile::Native,
    added: &[NewLayer],
    reflagged: &[NewLayer],
    own: impl Fn(usize) -> bool,
    own_flags: &HashMap<usize, &[NewLayer]>,
    work: &mut WriteWork,
) -> Result<crate::ext::docfile::Native, WriteError> {
    let key = SectionKey::new("Layer", None);
    let bytes = |sum: u64, l: &NewLayer| sum.saturating_add(ROW_BYTES).saturating_add(2 * l.name.len() as u64);
    let per_page = added.iter().fold(0u64, bytes).saturating_add(reflagged.iter().fold(0u64, bytes));
    let by_name: HashMap<&str, &NewLayer> = reflagged.iter().map(|l| (l.name.as_str(), l)).collect();
    let mut out = native.clone();
    for (h, page) in out.pages.iter_mut().enumerate() {
        if own(h) {
            // The page's own set, with the flags the save writes in it.
            let Some(flags) = own_flags.get(&h).filter(|f| !f.is_empty()) else { continue };
            work.hold(flags.iter().fold(0u64, bytes), WORDS_HELD)?;
            let by: HashMap<&str, &NewLayer> = flags.iter().map(|l| (l.name.as_str(), l)).collect();
            let section = with_added(page.sheet.section(&key), &[], &by, work)?;
            let sheet = Arc::make_mut(&mut page.sheet);
            sheet.sections.retain(|s| !(s.name.as_str() == "Layer" && s.ix.is_none()));
            if let Some(section) = section {
                sheet.sections.push(section);
            }
            continue;
        }
        work.hold(per_page, WORDS_HELD)?;
        let section = with_added(page.sheet.section(&key), added, &by_name, work)?;
        let sheet = Arc::make_mut(&mut page.sheet);
        sheet.sections.retain(|s| !(s.name.as_str() == "Layer" && s.ix.is_none()));
        if let Some(section) = section {
            sheet.sections.push(section);
        }
    }
    work.hold(per_page, WORDS_HELD)?;
    out.new_page_layers = with_added(native.new_page_layers.as_ref(), added, &by_name, work)?;
    Ok(out)
}

/// Adds the names of the layers of `section` (a `Layer` section the markup gives a page: what a page of the file reads) to `into`, each row a step.
pub(crate) fn names_of(section: Option<&Section>, into: &mut HashSet<String>, work: &mut WriteWork) -> Result<(), WriteError> {
    let Some(section) = section else { return Ok(()) };
    for row in section.rows.iter() {
        work.charge_steps(1)?;
        if let Some(name) = row.cells.get("Name").and_then(|c| c.value.as_ref()).map(|v| v.text())
            && !into.contains(name)
        {
            work.hold(ROW_BYTES.saturating_add(name.len() as u64), WORDS_HELD)?;
            into.insert(name.to_owned());
        }
    }
    Ok(())
}

fn starved(held: usize) -> WriteError {
    WriteError::Limit { what: "memory for the layers of a page", max: held as u64 }
}

/// The markup of the layers `layers` that the save declares, between `head` and `tail` (what opens and closes the set or the element round them), each a `draw:layer` under
/// the prefix `draw` with `on_each` (a declaration of it, or nothing) on its tag; each attribute is charged as the splice charges one.
///
/// **What it costs**: the bytes of the whole text, every name as it is escaped (a `"` is six bytes written, an `&` five) and the fixed
/// markup of each layer, are added up and charged to the memory a save may hold, and to the bytes it writes, **before a byte of it is made**; the text is made in one buffer
/// of exactly that size, and a name is escaped into it a character at a time (no copy of it is made beside it).
fn layers_text(
    draw: &str,
    on_each: &str,
    (head, tail): (&str, &str),
    layers: &[NewLayer],
    work: &mut WriteWork,
    limits: &crate::limits::Limits,
) -> Result<String, WriteError> {
    let len = |s: &str| s.len() as u64;
    // `<draw:layer` and the declaration, ` draw:name="`, the closing quote and `/>`.
    let each = 1 + len(draw) + len(":layer") + len(on_each) + 1 + len(draw) + len(":name=\"") + 1 + 2;
    let mut total = len(head).saturating_add(len(tail));
    for layer in layers {
        work.charge_steps(1)?;
        total = total.saturating_add(each).saturating_add(splice::escaped_len(&layer.name, b'"'));
        if let Some(display) = layer.display() {
            total = total.saturating_add(1 + len(draw) + len(":display=\"") + len(display) + 1);
        }
        if layer.protected {
            total = total.saturating_add(1 + len(draw) + len(":protected=\"true\""));
        }
    }
    work.hold(total, WORDS_HELD)?;
    let bytes = usize::try_from(total).map_err(|_| WriteError::Limit { what: WORDS_HELD, max: work.memory_cap })?;
    work.charge_copy(bytes, limits)?;
    let mut text = String::new();
    text.try_reserve_exact(bytes).map_err(|_| WriteError::Limit { what: WORDS_HELD, max: work.memory_cap })?;
    text.push_str(head);
    for layer in layers {
        work.charge_attribute(limits)?;
        for piece in ["<", draw, ":layer", on_each, " ", draw, ":name=\""] {
            text.push_str(piece);
        }
        for c in layer.name.chars() {
            match splice::escaped(c, b'"') {
                Some(escaped) => text.push_str(escaped),
                None => text.push(c),
            }
        }
        text.push('"');
        if let Some(display) = layer.display() {
            work.charge_attribute(limits)?;
            for piece in [" ", draw, ":display=\"", display, "\""] {
                text.push_str(piece);
            }
        }
        if layer.protected {
            work.charge_attribute(limits)?;
            for piece in [" ", draw, ":protected=\"true\""] {
                text.push_str(piece);
            }
        }
        text.push_str("/>");
    }
    text.push_str(tail);
    Ok(text)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/elements/layers/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/odg/src/write/elements/layers/kani_proofs.rs"]
mod kani_proofs;
