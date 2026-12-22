//! What a read holds while it goes through a file, and the order the parts of the file are read in.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{DocProps, Document, Master, Page, RawAttrs, RawNode, ShapeList, SharedVec, Sheet, VsdxHeld};
use diacraft_sheetxml::model::cost::push_bytes;
use diacraft_sheetxml::passthrough::element_cost;
use diacraft_sheetxml::price::{POINTER_BYTES, SHEET_BYTES, arc_str, block};
use diacraft_sheetxml::{Caps, SheetReader, Warnings};

use crate::carried::Named;
use crate::error::Error;
use crate::limits::{Limits, TREE_ITEM_BYTES};
use crate::ns::{Scope, Space, enter};
use crate::report::{ELEMENT_UNKNOWN, MACROS_LEFT_OUT, PART_LEFT_OUT, PARTS_REPEATED, Report};
use crate::shapes::{MasterShapes, Part, Under};
use crate::tables::{Fonts, Palette};
use crate::values::{flag, whole};

/// The parts of the root that the drawing takes.
const TAKEN: [&str; 11] = [
    "DocumentProperties",
    "DocumentSettings",
    "Colors",
    "FaceNames",
    "Fonts",
    "StyleSheets",
    "DocumentSheet",
    "Masters",
    "Pages",
    "Windows",
    "HeaderFooter",
];

/// The parts a new drawing has no place for.
const LEFT_OUT: [&str; 9] =
    ["PrintSetup", "EventList", "EmailRoutingData", "DataConnections", "DataRecordSets", "RibbonX", "UserCustomUI", "Validation", "SolutionXML"];

/// The macro project: never run, never decoded.
const MACROS: &str = "VBProjectData";

/// The one part that may stand several times.
const ANY_NUMBER: &str = "SolutionXML";

/// The attributes of a page the model has no field for.
const PAGE_ATTRIBUTES: [&str; 5] = ["ViewScale", "ViewCenterX", "ViewCenterY", "ReviewerID", "AssociatedPage"];

/// The attributes of a master the model has no field for.
const MASTER_ATTRIBUTES: [&str; 7] = ["BaseID", "MatchByName", "IconSize", "Prompt", "Hidden", "IconUpdate", "AlignName"];

/// The tables and the sheet the model writes before a header and footer.
const AFTER_TABLES: u32 = 4;

/// The state of one read.
pub(crate) struct Reader<'l> {
    pub limits: &'l Limits,
    /// The cells, the items and the bytes of the whole document.
    pub sheets: SheetReader,
    /// What the shared reader says of a cell: nothing here that the summary does not count itself.
    pub quiet: Warnings,
    pub notes: Report,
    pub palette: Palette,
    pub fonts: Fonts,
    /// The numbers of the styles there are.
    pub styles: HashSet<u32>,
    pub masters: HashMap<u32, MasterShapes>,
    pub shapes_left: usize,
    /// The bytes all pictures and icons may still decode to.
    pub(crate) binary_left: usize,
    /// The pictures so far, which number their names.
    pub pictures: usize,
    /// The types of geometry rows, each text held once.
    row_types: HashMap<&'static str, Arc<str>>,
}

/// The sheet, the shapes and the connections of a page or a master; no sheet when the element holds no core one.
type Contents = (Option<Arc<Sheet>>, ShapeList, diacraft_doc::Connects);

impl<'l> Reader<'l> {
    /// A reader that may hold `bytes` bytes of memory for the tree and the model.
    pub(crate) fn new(limits: &'l Limits, bytes: u64) -> Reader<'l> {
        let caps = Caps { cells: limits.cells, items: limits.xml_items, formula_nodes: limits.formula_nodes };
        Reader {
            limits,
            sheets: SheetReader::new(caps).with_bytes(bytes),
            quiet: Warnings::new(0),
            notes: Report::default(),
            palette: Palette::default(),
            fonts: Fonts::default(),
            styles: HashSet::from([0]),
            masters: HashMap::new(),
            shapes_left: limits.shapes,
            binary_left: limits.all_binary_bytes,
            pictures: 0,
            row_types: HashMap::new(),
        }
    }

    /// The one text of a geometry row's type.
    pub(crate) fn row_type(&mut self, kind: &'static str) -> Arc<str> {
        Arc::clone(self.row_types.entry(kind).or_insert_with(|| Arc::from(kind)))
    }

    /// Reads the parts of `root`, whatever their order, into a new drawing. Each part's tree is let go once it is read.
    pub(crate) fn document(&mut self, mut root: El) -> Result<Document, Error> {
        let (sc, _) = enter(&Scope::empty(), &root)?;
        let mut parts = self.parts(std::mem::take(&mut root.children), &sc)?;
        let mut doc = Document::new_blank();
        doc.title = Arc::from("");
        self.tables(&mut parts, &sc, &mut doc)?;
        if let Some(el) = parts.remove("Masters") {
            let masters = self.read_masters(el, &sc)?;
            doc.masters = SharedVec::from_vec(masters);
        }
        // With no page the new drawing's own stays.
        if let Some(el) = parts.remove("Pages") {
            let blank = doc.pages.get(0).map(|page| Arc::clone(&page.sheet)).unwrap_or_default();
            let pages = self.read_pages(el, &sc, &blank)?;
            if !pages.is_empty() {
                doc.pages = SharedVec::from_vec(pages);
            }
        }
        self.about(&mut parts, &sc, &mut doc)?;
        // The connections that only a glue formula records, as the reader of the format's successor finds them.
        diacraft_doc::formula_glue::derive_document(&mut doc);
        doc.check_limits()?;
        Ok(doc)
    }

    /// The parts by their names: the first of each kind, with the rest counted.
    fn parts(&mut self, children: Vec<Node>, sc: &Scope) -> Result<BTreeMap<&'static str, El>, Error> {
        let mut parts = BTreeMap::new();
        let mut left_out: HashSet<&str> = HashSet::new();
        for node in children {
            let Node::El(el) = node else { continue };
            let (_, space) = enter(sc, &el)?;
            let local = el.local();
            // One edition's reference spells this part in another way.
            let local = if local == "DataRecordsets" { "DataRecordSets" } else { local };
            if space == Space::Foreign {
                self.notes.note(ELEMENT_UNKNOWN, local);
            } else if let Some(name) = TAKEN.iter().find(|name| **name == local) {
                if parts.contains_key(name) {
                    self.notes.note(PARTS_REPEATED, local);
                } else {
                    parts.insert(*name, el);
                    continue;
                }
            } else if let Some(name) = LEFT_OUT.iter().chain([&MACROS]).find(|name| **name == local) {
                if *name != ANY_NUMBER && !left_out.insert(name) {
                    self.notes.note(PARTS_REPEATED, local);
                } else if *name == MACROS {
                    self.notes.note(MACROS_LEFT_OUT, "");
                } else {
                    self.notes.note(PART_LEFT_OUT, local);
                }
            } else {
                self.notes.note(ELEMENT_UNKNOWN, local);
            }
            self.let_go(el);
        }
        Ok(parts)
    }

    /// Gives back the memory of a tree that is read.
    fn let_go(&mut self, el: El) {
        let held = element_cost(&el) as u64;
        drop(el);
        self.sheets.give_bytes(held.saturating_mul(TREE_ITEM_BYTES));
    }

    /// The parts every sheet reads its numbers by, and then the document's own sheet.
    fn tables(&mut self, parts: &mut BTreeMap<&'static str, El>, sc: &Scope, doc: &mut Document) -> Result<(), Error> {
        if let Some(el) = parts.remove("Colors") {
            doc.colors = Arc::new(self.colours(&el, &enter(sc, &el)?.0)?);
            self.let_go(el);
        }
        if let Some(el) = parts.remove("Fonts") {
            doc.fonts = Arc::new(self.old_fonts(&el, &enter(sc, &el)?.0)?);
            self.let_go(el);
        }
        if let Some(el) = parts.remove("FaceNames") {
            doc.fonts = Arc::new(self.faces(&el, &enter(sc, &el)?.0)?);
            self.let_go(el);
        }
        if let Some(el) = parts.remove("StyleSheets") {
            let mut styles: Vec<_> = doc.styles.iter().cloned().collect();
            self.styles(&el, &enter(sc, &el)?.0, &mut styles)?;
            doc.styles = SharedVec::from_vec(styles);
            self.let_go(el);
        }
        if let Some(el) = parts.remove("DocumentSheet") {
            let (mut sheet, _) = self.sheet(&el, &enter(sc, &el)?.0)?;
            self.keep_attributes(&el, &["UniqueID", "Name", "NameU"], &mut sheet.raw)?;
            self.sheets.take_bytes(SHEET_BYTES)?;
            doc.sheet = Arc::new(sheet);
            self.let_go(el);
        }
        Ok(())
    }

    /// The properties, the settings and the window: they name pages and styles, so they come last.
    fn about(&mut self, parts: &mut BTreeMap<&'static str, El>, sc: &Scope, doc: &mut Document) -> Result<(), Error> {
        let pages: HashSet<u32> = doc.pages.iter().map(|page| page.id).collect();
        let named = Named { pages: &pages };
        if let Some(el) = parts.remove("DocumentProperties") {
            let (title, props) = self.properties(&el, &enter(sc, &el)?.0)?;
            doc.title = title.unwrap_or_default();
            if props != DocProps::default() {
                doc.props = Arc::new(props);
            }
            self.let_go(el);
        }
        if let Some(el) = parts.remove("DocumentSettings") {
            let settings = self.settings(&el, &enter(sc, &el)?.0, &named)?;
            doc.passthrough.push(0, RawNode::Element(settings));
            self.let_go(el);
        }
        if let Some(el) = parts.remove("HeaderFooter") {
            let header = self.header_footer(&el, &enter(sc, &el)?.0, &named)?;
            doc.passthrough.push(AFTER_TABLES, RawNode::Element(header));
            self.let_go(el);
        }
        if let Some(el) = parts.remove("Windows") {
            let windows = self.windows(&el, &enter(sc, &el)?.0, &named)?;
            doc.vsdx = windows.map(|windows| Arc::new(VsdxHeld { windows: Some(Arc::new(windows)), ..VsdxHeld::default() }));
            self.let_go(el);
        }
        Ok(())
    }

    /// The numbers of the elements called `local` in `el`, and one for each that has none, in their order: the first free number from `first` on.
    fn numbers(&mut self, el: &El, local: &str, first: u32) -> Vec<u32> {
        let mut taken: HashSet<u32> = el.children_named(local).filter_map(|child| child.attr("ID").and_then(whole)).collect();
        let mut next = first;
        let mut numbers = Vec::new();
        for child in el.children_named(local) {
            numbers.push(match child.attr("ID").and_then(whole) {
                Some(id) => id,
                None => {
                    self.notes.bad_value("ID", child.attr("ID").unwrap_or_default());
                    while !taken.insert(next) {
                        next = next.saturating_add(1);
                    }
                    next
                }
            });
        }
        numbers
    }

    fn read_masters(&mut self, el: El, sc: &Scope) -> Result<Vec<Arc<Master>>, Error> {
        let (inside, _) = enter(sc, &el)?;
        let mut numbers = self.numbers(&el, "Master", 0).into_iter();
        let mut masters = Vec::new();
        for node in el.children {
            let Node::El(child) = node else { continue };
            let number = if child.is("Master") { numbers.next() } else { None };
            if let (Some(within), Some(id)) = (self.ours(&inside, &child, "Master")?, number) {
                if self.masters.contains_key(&id) {
                    self.notes.note(PARTS_REPEATED, child.local());
                } else if masters.len() >= self.limits.masters {
                    return Err(Error::TooMuch { what: "masters", most: self.limits.masters as u64 });
                } else {
                    let master = self.master(&child, &within, id, masters.len())?;
                    masters.push(Arc::new(master));
                }
            }
            self.let_go(child);
        }
        Ok(masters)
    }

    fn master(&mut self, el: &El, sc: &Scope, id: u32, before: usize) -> Result<Master, Error> {
        let names = [el.attr("Name"), el.attr("NameU"), el.attr("UniqueID")];
        self.pay_for(std::mem::size_of::<Master>(), before, &names)?;
        let mut part = Part::default();
        let (sheet, shapes, connects) = self.contents(&mut part, el, sc, Under::InMaster)?;
        let mut icon = None;
        for child in el.elements().filter(|child| child.is("Icon")) {
            if enter(sc, child)?.1 != Space::Core || icon.is_some() {
                continue;
            }
            icon = self.icon(child)?;
        }
        let called = names[1].or(names[0]).map_or_else(|| id.to_string(), |name| name.chars().take(60).collect());
        let members = part.shapes.into_iter().map(|(id, noticed)| (id, noticed.member)).collect();
        self.masters.insert(id, MasterShapes { name: called, members, top: shapes.iter().map(|shape| shape.id).collect() });
        let mut raw = RawAttrs::new();
        self.keep_attributes(el, &MASTER_ATTRIBUTES, &mut raw)?;
        let [name, name_u, unique_id] = names.map(|name| name.map(Arc::from));
        let pattern_flags = el.attr("PatternFlags").and_then(whole);
        Ok(Master { id, name, name_u, unique_id, pattern_flags, icon, sheet: sheet.unwrap_or_default(), shapes, connects, raw, ..Master::default() })
    }

    /// The icon of a master as the model holds it: its base64 with no white space, once it is known to decode.
    fn icon(&mut self, el: &El) -> Result<Option<Arc<str>>, Error> {
        if self.decode(el)?.is_none() {
            return Ok(None);
        }
        let text: String = crate::picture::pieces(el).flat_map(|piece| piece.split([' ', '\t', '\r', '\n'])).collect();
        self.sheets.take_bytes(arc_str(text.len()))?;
        Ok((!text.is_empty()).then(|| Arc::from(text)))
    }

    fn read_pages(&mut self, el: El, sc: &Scope, blank: &Arc<Sheet>) -> Result<Vec<Arc<Page>>, Error> {
        let (inside, _) = enter(sc, &el)?;
        let mut numbers = self.numbers(&el, "Page", 1).into_iter();
        let mut seen: HashSet<u32> = HashSet::new();
        let mut pages = Vec::new();
        for node in el.children {
            let Node::El(child) = node else { continue };
            let number = if child.is("Page") { numbers.next() } else { None };
            if let (Some(within), Some(id)) = (self.ours(&inside, &child, "Page")?, number) {
                if !seen.insert(id) {
                    self.notes.note(PARTS_REPEATED, child.local());
                } else if pages.len() >= self.limits.pages {
                    return Err(Error::TooMuch { what: "pages", most: self.limits.pages as u64 });
                } else {
                    let page = self.page(&child, &within, id, pages.len(), blank)?;
                    pages.push(Arc::new(page));
                }
            }
            self.let_go(child);
        }
        Ok(pages)
    }

    fn page(&mut self, el: &El, sc: &Scope, id: u32, before: usize, blank: &Arc<Sheet>) -> Result<Page, Error> {
        let named = |name: &str| el.attr(name).filter(|value| !value.is_empty());
        let (name, name_u) = (named("Name"), named("NameU"));
        self.pay_for(std::mem::size_of::<Page>(), before, &[name, name_u])?;
        let fallback = format!("Page-{}", before.saturating_add(1));
        let mut page = Page::new(id, name.or(name_u).unwrap_or(&fallback));
        page.name_u = name_u.map(Arc::from);
        page.background = flag(el, "Background");
        page.back_page = el.attr("BackPage").and_then(whole);
        self.keep_attributes(el, &PAGE_ATTRIBUTES, &mut page.raw)?;
        let (sheet, shapes, connects) = self.contents(&mut Part::default(), el, sc, Under::Nothing)?;
        // A page with no core sheet has the size and the scale a new one has.
        page.sheet = sheet.unwrap_or_else(|| Arc::clone(blank));
        page.shapes = shapes;
        page.connects = connects;
        Ok(page)
    }

    /// The memory of a page or a master of `size` bytes after `before` others, with its sheet and its names.
    fn pay_for(&mut self, size: usize, before: usize, names: &[Option<&str>]) -> Result<(), Error> {
        let strings = names.iter().flatten().fold(0u64, |sum, name| sum.saturating_add(arc_str(name.len())));
        self.sheets.take_items(1)?;
        let bytes = block(size).saturating_add(SHEET_BYTES).saturating_add(push_bytes(before, POINTER_BYTES)).saturating_add(strings);
        Ok(self.sheets.take_bytes(bytes)?)
    }

    /// What a page and a master hold alike: a sheet, shapes and connections.
    fn contents(&mut self, part: &mut Part, el: &El, sc: &Scope, under: Under) -> Result<Contents, Error> {
        let mut sheet = None;
        let mut shapes = Vec::new();
        let mut connects = Vec::new();
        let mut links: Vec<&El> = Vec::new();
        for child in el.elements() {
            let Some((inside, space)) = self.known(sc, child)? else { continue };
            match child.local() {
                _ if space != Space::Core => self.notes.note(ELEMENT_UNKNOWN, child.local()),
                "PageSheet" if sheet.is_none() => {
                    let (mut made, _) = self.sheet(child, &inside)?;
                    self.keep_attributes(child, &["UniqueID"], &mut made.raw)?;
                    sheet = Some(Arc::new(made));
                }
                "Shapes" => self.shapes(part, child, &inside, 1, under, &mut shapes)?,
                // A connection names shapes, so it waits until all of them are read. It is entered again then: a list that waits is not open.
                "Connects" => links.push(child),
                "Icon" if under == Under::InMaster => {}
                local => self.notes.note(ELEMENT_UNKNOWN, local),
            }
        }
        for child in links {
            self.connects(part, child, &enter(sc, child)?.0, &mut connects)?;
        }
        Ok((sheet, ShapeList::from_vec(shapes), Reader::connects_of(connects)))
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/vdx/src/reader/tests.rs"]
mod tests;
