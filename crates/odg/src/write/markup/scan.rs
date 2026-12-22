//! Where the elements a save may change lie in the bytes of a part: the pages and each page's shape elements, numbered as the reader numbers them,
//! with where each lies, what holds it and the namespace declarations in force on it.
//!
//! The numbering is the reader's (`read::shapes::number`): a hyperlink wrapper's children are numbered as a group's, and any element that is no
//! drawing shape is skipped with everything in it. Names are matched by namespace with the reader's own `ns_of_uri`, never by prefix. The pages are
//! the `draw:page` children of `office:drawing` in `content.xml` and the `style:master-page` children of `office:master-styles` in `styles.xml`.
//! **Cost**: one pass by the container's tag scan ([`diacraft_container::xml_scan`]), an entry of 40 to 60 bytes a shape element, counted
//! ([`WriteWork::scan_bytes`], [`WriteWork::elements_walked`], [`WriteWork::attribute_bytes`]); a part past a cap is refused as the scan reaches it,
//! and a namespace lookup is a read of a shared snapshot ([`Scopes`]).
mod close;
mod kind;
mod open;
mod scan_page;
mod scopes;

use std::collections::{BTreeSet, HashMap, HashSet};

use diacraft_container::Work;
use diacraft_container::xml_scan::{AttrSpan, Tag, TagKind, is_blank, scan_tags};

use crate::limits::Limits;
use crate::read::values::names::{Ns, ns_of_uri};
use crate::write::{WriteError, WriteWork, splice};
pub(crate) use kind::Kind;
pub(crate) use scan_page::ScanPage;
pub(crate) use scopes::Scopes;

pub(crate) use crate::ns::{
    DR3D as DR3D_URI, DRAW as DRAW_URI, FO as FO_URI, OFFICE as OFFICE_URI, STYLE as STYLE_URI, SVG as SVG_URI, TEXT as TEXT_URI,
};
/// The URI of DiaCraft's extension: the scan keeps the least prefix bound to it, as it does for ODF's own, so that an attribute of
/// the extension is written under the prefix the place already binds.
pub(crate) const DIACRAFT_URI: &str = diacraft_doc::DIACRAFT_URN;
/// How many namespaces the scan keeps the least prefix of: ODF's `draw`, `svg`, `fo`, `style`, `text` and `dr3d`, and DiaCraft's.
pub(crate) const ODF_NAMESPACES: usize = 7;

/// The most namespace declarations a scan keeps: a real part declares a few dozen. Past it the part is refused, so that no chain a prefix is
/// looked up in is long.
const MOST_DECLARATIONS: usize = 100_000;

/// The most automatic styles a scan keeps.
const MOST_STYLES: usize = 1_000_000;

/// The most `href` attributes a scan keeps.
const MOST_REFERENCES: usize = 4_000_000;

/// The most font faces a scan keeps.
const MOST_FACES: usize = 100_000;

/// The most markers a scan keeps.
const MOST_MARKERS: usize = 100_000;

/// The most `draw:layer` elements of the document's layer set the scan notes: as many as a page's `Layer` section holds rows (the reader refuses a set of more).
const MOST_LAYERS: usize = diacraft_doc::MAX_ROWS_PER_SECTION;

/// The most common styles a part's scan keeps: the most style sheets a drawing holds (the reader refuses a file of more).
const MOST_COMMON_STYLES: usize = diacraft_doc::MAX_STYLES;

/// The prefixes the element that holds the pages binds to the three namespaces an annotation's elements are in that the scan does not track in every scope.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct HolderNames {
    pub office: Option<String>,
    pub dc: Option<String>,
    pub meta: Option<String>,
}

/// A shape element of a page.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ScanShape {
    /// The range of [`Scan::kids`] that holds this shape's kids, for a shape the scan was asked to look inside.
    pub kids: (u32, u32),
    pub kind: Kind,
    /// The start tag: from its `<` to after its `>`.
    pub open: (usize, usize),
    /// Where the end tag starts, and where the element ends. An element written empty ends where its tag does, and has no end tag.
    pub close_start: usize,
    pub end: usize,
    /// Where the element's unit starts: the white space directly before it when that is all that stands between it and what came before,
    /// else the element's own start. A unit moves and goes with its element, so that the layout around it stays as the file laid it out.
    pub lead: usize,
    /// The ordinal of the shape element that holds this one, or 0 for the page.
    pub parent: u32,
    /// What its start tag sees of the namespace declarations in force on it: the number of a snapshot of [`Scopes`].
    pub scope: u32,
}

/// The family of an automatic style.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Fam {
    Graphic,
    Paragraph,
    Text,
    /// A `text:list-style` (named `L` and a number, as LibreOffice names them).
    List,
    /// A `drawing-page` style (a page's or a master page's background).
    DrawingPage,
    /// Any other family: a list style, a table style, a chart style.
    Other,
    /// A page layout (`style:page-layout`): its names are numbered apart from the styles' (`PM1`, `PM2`).
    Layout,
}

/// A `style:graphic-properties`, `style:paragraph-properties` or `style:text-properties` element of a style.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PropsTag {
    pub open: (usize, usize),
    /// Written empty (`<.../>`): the element has no end tag.
    pub empty: bool,
    pub end: usize,
    pub scope: u32,
}

/// An automatic style element of `office:automatic-styles`.
#[derive(Clone, Debug)]
pub(crate) struct StyleDef {
    pub family: Fam,
    /// The qualified name of the element as written.
    pub qname: String,
    pub name: String,
    /// Where the value of `style:name` is, between its quotes.
    pub name_value: (usize, usize),
    /// The unit of the style: the white space before it when that is all that stands between it and what came before, else its own start.
    pub lead: usize,
    pub open: (usize, usize),
    pub empty: bool,
    pub close_start: usize,
    pub end: usize,
    pub scope: u32,
    /// The graphic, paragraph and text properties it holds, by that order.
    pub props: [Option<PropsTag>; 3],
}

/// `office:styles` of `styles.xml`: where a common element (a marker) is put to be the last.
#[derive(Clone, Debug)]
pub(crate) struct CommonStyles {
    pub open: (usize, usize),
    pub empty: bool,
    pub close_start: usize,
    pub end: usize,
    pub scope: u32,
    /// The qualified name as written, which an element written empty is opened and closed under.
    pub qname: String,
}

/// `office:font-face-decls` of a part: where a `style:font-face` is put to be the last.
#[derive(Clone, Debug)]
pub(crate) struct FaceDecls {
    pub open: (usize, usize),
    pub empty: bool,
    pub close_start: usize,
    pub end: usize,
    pub scope: u32,
    /// The qualified name as written, which an element written empty is opened and closed under.
    pub qname: String,
}

/// A `draw:marker` of `office:styles`: its name and the form it draws, and where its unit is (the blank run before it, and its end).
#[derive(Clone, Debug)]
pub(crate) struct MarkerDef {
    pub name: String,
    pub view_box: Option<String>,
    pub d: Option<String>,
    pub lead: usize,
    pub end: usize,
}

/// A common `style:style` of `office:styles` of `styles.xml`: its name and family, and where its unit is (the blank run before it, and its end). What a save
/// that takes a style sheet the model no longer has out of the file removes.
#[derive(Clone, Debug)]
pub(crate) struct CommonStyleDef {
    pub name: String,
    pub family: String,
    pub lead: usize,
    pub end: usize,
}

/// A `style:font-face` of `office:font-face-decls`: the name a style names it by and the family it stands for, its quotes taken off.
#[derive(Clone, Debug)]
pub(crate) struct FaceDef {
    pub name: String,
    pub family: String,
}

/// A `draw:layer` of the document's layer set that the reader makes a `Layer` row of (the first `draw:layer-set` of `office:master-styles` of `styles.xml`): its
/// start tag, the scope it sees and its `draw:name` as the reader reads it. What a save that changes a layer's `Visible`, `Print` or `Lock` writes on.
#[derive(Clone, Debug)]
pub(crate) struct LayerTag {
    pub open: (usize, usize),
    pub scope: u32,
    pub name: String,
}

/// A `style:page-layout` of `office:automatic-styles`.
#[derive(Clone, Debug)]
pub(crate) struct LayoutDef {
    pub name: String,
    /// Where the value of `style:name` is, between its quotes.
    pub name_value: (usize, usize),
    pub lead: usize,
    pub empty: bool,
    pub end: usize,
    pub props: Option<PropsTag>,
}

/// The `office:automatic-styles` element of a part: where a style is put to be the last.
#[derive(Clone, Debug)]
pub(crate) struct AutoStyles {
    pub open: (usize, usize),
    pub empty: bool,
    pub close_start: usize,
    pub end: usize,
    pub scope: u32,
    /// The qualified name as written, which a tag that is written empty is opened and closed under.
    pub qname: String,
    /// The part has no such element: this one is the place a save makes it in (`open`, `close_start` and `end` are all the start of `office:body`), and
    /// the element is written, with the styles put in it, only if a style is put in it (`write::styles`).
    pub made: bool,
}

/// The `office:body` of `content.xml`: where a part that has no `office:automatic-styles` gets one (before the body, after `office:font-face-decls`, where the
/// schema puts it).
#[derive(Clone, Debug)]
pub(crate) struct BodyAt {
    /// Where the body's start tag starts.
    pub start: usize,
    /// The body's qualified name as written; the new element is in the same namespace, so under the same prefix.
    pub qname: String,
    /// What the body's start tag sees of the namespace declarations (the scan took it).
    pub scope: u32,
    /// The body's own start tag declares a prefix: one that may be the body's own, so the new element, which is not inside the body, cannot be written
    /// under it.
    pub declares: bool,
}

/// What a shape holds that a save may edit inside it, found for the shapes a save asks for.
#[derive(Clone, Debug)]
pub(crate) enum Kid {
    /// `draw:enhanced-geometry`.
    Geometry { open: (usize, usize), empty: bool, end: usize, scope: u32 },
    /// `text:p` or `text:h`, in document order: `lead` is where its unit starts (the white space before it), and `item` the list item it is the child of, as the
    /// place of a [`Kid::Item`] in the same list.
    Para { open: (usize, usize), empty: bool, close_start: usize, end: usize, scope: u32, lead: usize, item: Option<usize>, list: Option<usize> },
    /// `text:list-item` or `text:list-header` that holds a paragraph, with how many elements it holds.
    Item { lead: usize, end: usize, children: u32, header: bool },
    /// A `text:soft-page-break` between paragraphs (R10 item 1): a direct child of the shape or of its `draw:text-box` (one in a list item is inside the item's unit,
    /// which a paragraph put in goes beside). It is an anchor at the start of the paragraph that follows it: it stays with that paragraph while the plan keeps it (a paragraph put in before it goes before the break), and a block that writes it whole or takes it out carries it over by the mapping.
    Break { lead: usize, end: usize },
    /// The outermost `text:list` of a shape's text: a paragraph in a list of any depth is inside it, and the place outside it is where a paragraph that is not
    /// the list's goes.
    List { lead: usize, end: usize },
    /// `svg:title` or `svg:desc`, a direct child of the shape: `desc` says which, `lead` is where its unit starts (the white space before it) and `end` where the
    /// element ends, and `content` is what is between its tags. `plain` is whether the reader reads it as a row: character data and some of it, and no attribute but a declaration.
    Alt { desc: bool, plain: bool, lead: usize, end: usize, content: (usize, usize) },
    /// `draw:glue-point`, a direct child of the shape: a glue point the file declares as an element. `open` is its start tag, `lead` where its unit starts (the white space
    /// before it) and `end` where the element ends.
    Glue { open: (usize, usize), lead: usize, end: usize, scope: u32 },
    /// Any other direct child of a `draw:frame`, for a flip that has to judge what the frame shows: what it is, its start tag, where its unit starts, where its content
    /// ends and where the element ends (an element written empty ends where its tag does, and its content with it).
    Child { what: ChildKind, open: (usize, usize), lead: usize, close_start: usize, end: usize },
}

/// What a child of a `draw:frame` is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChildKind {
    TextBox,
    Image,
    /// An embedded object, an applet, a plug-in, a floating frame or a table.
    Object,
    /// `office:event-listeners`.
    Listeners,
    /// An element of another namespace than ODF's: an extension, kept wherever it is.
    Foreign,
    /// Any other element of ODF's.
    Schema,
}

/// An `href` attribute: which page and shape element it is in (the nearest that is numbered; 0 for none), what element holds it, and its
/// text.
#[derive(Debug)]
pub(crate) struct HrefAt {
    pub page: Option<u32>,
    pub shape: u32,
    pub holder: Holder,
    pub href: String,
}

/// Which element an `href` is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Holder {
    /// `draw:object`: a sub-document in a folder.
    Object,
    /// `draw:object-ole`: an object in one file.
    Ole,
    /// `draw:image`: a picture.
    Image,
    /// Another element of the standard that loads a picture by its `href`: `draw:fill-image`, `draw:stroke-image`, `style:background-image` and `text:list-level-style-image`
    /// (a fill, a stroke, a background and a bullet).
    StyleImage,
    /// Any other element.
    Other,
}

/// A child of a flat drawing's root, `office:document`: where its start tag starts (a place a save may put another child before it), the namespaces its start tag
/// sees, its qualified name as written, and whether its start tag declares a prefix of its own.
#[derive(Clone, Debug)]
pub(crate) struct RootChild {
    pub start: usize,
    pub scope: u32,
    pub qname: String,
    pub declares: bool,
}

/// What a scan of a part found.
#[derive(Default)]
pub(crate) struct Scan {
    /// The root is `office:document`: the part is a flat drawing, whose children [`Scan::children`] holds.
    pub flat: bool,
    /// For a flat drawing, when the scan was asked for the styles: the first of each of the eight children, by [`crate::package::flat::Child::rank`].
    pub children: [Option<RootChild>; 8],
    pub pages: Vec<ScanPage>,
    pub scopes: Scopes,
    pub hrefs: Vec<HrefAt>,
    /// The automatic styles, the page layouts and `office:automatic-styles` itself, when the scan was asked for them.
    pub defs: Vec<StyleDef>,
    pub layouts: Vec<LayoutDef>,
    pub auto: Option<AutoStyles>,
    /// `office:styles` and the markers it holds, in `styles.xml`.
    pub common: Option<CommonStyles>,
    /// The first `office:master-styles` of `styles.xml`, and the first `draw:layer-set` in it, the document's: where a layer the save adds is put.
    pub master_styles: Option<CommonStyles>,
    pub layer_set: Option<CommonStyles>,
    /// The `draw:layer` elements of that layer set, in order.
    pub doc_layers: Vec<LayerTag>,
    /// `office:font-face-decls`, when the part has it and the scan was asked for the styles.
    pub fonts: Option<FaceDecls>,
    pub markers: Vec<MarkerDef>,
    /// The common `style:style` elements of `office:styles`, in document order (`styles.xml`).
    pub common_styles: Vec<CommonStyleDef>,
    /// The markers of DiaCraft's own name that a `draw:marker-start` or `draw:marker-end` of the part names, when the scan was asked for the styles (what a
    /// save looks at to tell a marker that no style names from one that a style does). At most 45 times 100.
    pub marker_refs: BTreeSet<splice::styles::markers::Def>,
    /// The font faces the part declares, when the scan was asked for the styles.
    pub faces: Vec<FaceDef>,
    /// `office:body` of `content.xml`, when the scan was asked for the styles.
    pub body: Option<BodyAt>,
    /// What the start tag of the first `office:drawing` of `content.xml` sees of the namespace declarations (the scope a page put in it sees), when the scan was asked for the
    /// styles.
    pub drawing_scope: Option<u32>,
    /// The `office:version` the part's root declares, `None` when it declares none.
    pub version: Option<String>,
    pub kids: Vec<Kid>,
    /// The largest number in an id of the form `id` and digits that an `xml:id` or `draw:id` of the part holds, when the scan was asked for the
    /// styles: a new id is one more.
    pub max_id: u64,
}

/// What a scan is asked to find besides the shape elements.
#[derive(Clone, Debug, Default)]
pub(crate) struct Ask {
    /// The automatic styles, the page layouts, the pages' and master pages' names and `office:automatic-styles`.
    pub styles: bool,
    /// The shapes to look inside, by the page's place in the part and the shape's ordinal: their paragraphs and their enhanced geometry.
    pub inside: HashSet<(usize, u32)>,
    /// The pages, by their place in the part, whose own layer set's layers are noted ([`ScanPage::layers`]).
    pub page_layers: HashSet<usize>,
    /// The pages, by their place in the part, whose annotation children are noted ([`ScanPage::annotations`]).
    pub annotation_pages: HashSet<usize>,
    /// The prefixes the element that holds the pages binds to ODF's office namespace, Dublin Core's and ODF's meta namespace are asked for, as a save that writes comments needs them
    /// ([`Scopes::holder_names`]). The model path's scan takes them whatever is asked (it takes the holder's bindings); a save into a file takes none unless this is set.
    pub holder_names: bool,
    /// The bindings of the element that holds the pages are taken, as the model path's scan takes them whatever is asked: a save into a file that puts a new shape which keeps the markup of its file
    /// (a callout, a dimension line or a 3-D scene a duplicate was made of) writes that markup against them.
    pub holder: bool,
}

/// Which part is scanned: it says where the pages are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PartKind {
    Content,
    Styles,
}

/// What an element is to the scan, from where it stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    Root,
    Body,
    Drawing,
    MasterStyles,
    Page,
    Shape(Kind),
    /// `office:automatic-styles`.
    AutoStyles,
    /// An automatic `style:style`.
    Style,
    /// `style:page-layout`.
    Layout,
    /// `style:graphic-properties`, `style:paragraph-properties` or `style:text-properties` of a style (0, 1, 2), or `style:page-layout-properties`
    /// (3) of a layout.
    Props(usize),
    /// The document's `draw:layer-set`, in `office:master-styles` of `styles.xml`.
    LayerSet,
    /// A `draw:layer` of it.
    DocLayer,
    /// A `draw:layer-set` of a page (a `draw:page`, or a master page), and a `draw:layer` of it.
    PageLayerSet,
    PageLayer,
    /// An `office:annotation` (or LibreOffice's `officeooo:annotation`) child of a page of `content.xml`.
    Annotation,
    /// `office:styles` of `styles.xml`, a `draw:marker` in it and a common `style:style` in it.
    Common,
    Marker,
    CommonStyle,
    /// `office:font-face-decls`, and a `style:font-face` in it.
    FontFaces,
    Face,
    Other,
}

/// What a prefix is bound to: the vocabulary it names, and which of ODF's own two namespaces (0 the drawing's, 1 the SVG one) it is when it is one.
#[derive(Clone, Copy)]
struct Binding {
    ns: Ns,
    odf: Option<usize>,
    /// The URI is one of the two W3C ones the reader folds into ODF's own.
    w3c: bool,
    /// The URI, by its place in [`Scanner::uris`].
    uri: u32,
}

/// An element being scanned.
struct Frame {
    role: Role,
    /// The prefixes the element declared, in order.
    declared: Vec<String>,
    /// The ordinal of the nearest numbered shape element at or above this one.
    shape: u32,
    /// Whether its children are numbered as shapes if they are.
    counting: bool,
    /// The element is a numbered shape, and the page it is on.
    numbered: Option<usize>,
    /// The element is a style, a layout or `office:automatic-styles`, by its place in the scan's lists (a style's, a layout's).
    def: Option<usize>,
    /// The element is a kid of a shape the scan looks inside, by its place in `Scan::kids`.
    kid: Option<usize>,
    /// The outermost `text:list` at or above this element, by its place in `Scan::kids`.
    list: Option<usize>,
    /// The element is the `draw:text-box` of a frame: a place where paragraphs, and a soft page break between them, stand.
    text_box: bool,
    /// The element is the one whose bindings [`Scopes::holder_binding`] gives (the first `office:drawing` or `office:master-styles`).
    holder: bool,
    /// The element is a child of a page that the schema puts before its shapes ([`ScanPage::first_place`]).
    leading: bool,
}

struct Scanner<'a> {
    bytes: &'a [u8],
    part: PartKind,
    scan: Scan,
    stack: Vec<Frame>,
    /// Each prefix in force, to what it is bound to, the innermost last.
    bound: HashMap<String, Vec<Binding>>,
    /// The prefixes in force that are bound to ODF's drawing namespace and to its svg namespace, in order: the first of each is the least.
    odf: [BTreeSet<String>; ODF_NAMESPACES],
    /// Namespace declarations met so far.
    decls: usize,
    /// The URI of each declaration met so far, in order (a [`Binding`] names its URI by its place here).
    uris: Vec<String>,
    /// The scope taken of the last shape, and the prefixes of the attribute names of the tag now being scanned (as places in the part).
    last_scope: Option<u32>,
    used: Vec<((usize, usize), Ns, bool)>,
    spans: Vec<AttrSpan>,
    work: &'a mut WriteWork,
    ask: &'a Ask,
    /// The shape being looked inside, by page and ordinal, and where its kids start in `Scan::kids`.
    inside: Option<((usize, u32), u32)>,
}

impl Scanner<'_> {
    fn visit(&mut self, tag: &Tag<'_>) -> Result<(), WriteError> {
        match tag.kind {
            TagKind::Close => {
                self.close(tag);
                Ok(())
            }
            TagKind::Open | TagKind::Empty => {
                self.work.elements_walked = self.work.elements_walked.saturating_add(1);
                self.open(tag)?;
                if tag.kind == TagKind::Empty {
                    self.close(tag);
                }
                Ok(())
            }
        }
    }

    /// The namespace and the local name of an element or attribute name here.
    fn ns_of<'n>(&self, name: &'n str, attribute: bool) -> (Ns, &'n str) {
        match name.split_once(':') {
            Some((prefix, local)) => (self.ns_of_prefix(prefix), local),
            None if attribute => (Ns::None, name),
            None => (self.ns_of_prefix(""), name),
        }
    }

    fn ns_of_prefix(&self, prefix: &str) -> Ns {
        if prefix == "xml" {
            return Ns::Xml;
        }
        self.bound.get(prefix).and_then(|stack| stack.last()).map_or(Ns::None, |b| b.ns)
    }

    /// Binds `prefix` to `uri` for the element being scanned: the prefix names `uri`'s vocabulary from here, and if `uri` is one of ODF's own
    /// the prefix is one of those a tag may write ODF's attributes under, and hides what the prefix was bound to before.
    fn bind(&mut self, prefix: &str, uri: &str, at: u32) {
        let odf = odf_kind(uri);
        let stack = self.bound.entry(prefix.to_owned()).or_default();
        if let Some(hidden) = stack.last().and_then(|b| b.odf) {
            self.odf[hidden].remove(prefix);
        }
        stack.push(Binding { ns: ns_of_uri(uri), odf, w3c: is_w3c(uri), uri: at });
        // The default namespace has no prefix to write a name under.
        if let (Some(kind), false) = (odf, prefix.is_empty()) {
            self.odf[kind].insert(prefix.to_owned());
        }
    }

    /// Undoes the last binding of `prefix`: what it was bound to before is in force again.
    fn unbind(&mut self, prefix: &str) {
        let Some(stack) = self.bound.get_mut(prefix) else { return };
        if let Some(gone) = stack.pop().and_then(|b| b.odf) {
            self.odf[gone].remove(prefix);
        }
        if let (Some(kind), false) = (stack.last().and_then(|b| b.odf), prefix.is_empty()) {
            self.odf[kind].insert(prefix.to_owned());
        }
    }

    /// Reads the tag's declarations into the bindings in force, and gives the prefixes it declared. Each binding is charged two steps (it is made
    /// and undone) before it is made.
    fn declare(&mut self) -> Result<Vec<String>, WriteError> {
        let mut made = Vec::new();
        for i in 0..self.spans.len() {
            let Some(a) = self.spans.get(i).copied() else { break };
            let name = self.bytes.get(a.name.0..a.name.1).unwrap_or_default();
            let prefix = if name == b"xmlns" {
                String::new()
            } else if let Some(p) = name.strip_prefix(b"xmlns:") {
                String::from_utf8_lossy(p).into_owned()
            } else {
                continue;
            };
            if self.decls >= MOST_DECLARATIONS {
                return Err(WriteError::Limit { what: "namespace declarations in a part", max: MOST_DECLARATIONS as u64 });
            }
            self.decls += 1;
            self.work.step();
            self.work.step();
            self.work.check_steps()?;
            let uri = crate::package::unescape(self.bytes.get(a.value.0..a.value.1).unwrap_or_default());
            self.scan.scopes.declared.insert(prefix.clone());
            // The URI is kept only where the holder's bindings are taken (the model path's): a save into a file walks and keeps what it did.
            let keeps = self.work.model_path || self.ask.holder;
            let at = if keeps { u32::try_from(self.uris.len()).unwrap_or(u32::MAX) } else { u32::MAX };
            self.bind(&prefix, &uri, at);
            if keeps {
                keep(&mut self.uris, uri, "memory for the namespace declarations of a part")?;
            }
            made.push(prefix);
        }
        Ok(made)
    }

    /// The scope of the shape whose start tag is being scanned: what its attribute names' prefixes stand for here, and the least prefixes in force
    /// bound to ODF's drawing and svg namespaces. Taken from the bindings in force now, so that no later lookup walks to find them.
    fn take_scope(&mut self) -> Result<u32, WriteError> {
        let bytes = self.bytes;
        self.used.clear();
        for a in &self.spans {
            let Some(name) = bytes.get(a.name.0..a.name.1) else { continue };
            let Some(colon) = name.iter().position(|b| *b == b':') else { continue };
            let Some(prefix) = name.get(..colon).and_then(|p| std::str::from_utf8(p).ok()) else { continue };
            if prefix == "xmlns" {
                continue;
            }
            let (ns, w3c) = if prefix == "xml" {
                (Ns::Xml, false)
            } else {
                self.bound.get(prefix).and_then(|stack| stack.last()).map_or((Ns::None, false), |b| (b.ns, b.w3c))
            };
            self.used.push(((a.name.0, a.name.0 + colon), ns, w3c));
        }
        let odf: [Option<&str>; ODF_NAMESPACES] = std::array::from_fn(|k| self.odf.get(k).and_then(|set| set.iter().next()).map(String::as_str));
        let scope = self.scan.scopes.scope_of(self.last_scope, bytes, &self.used, &odf)?;
        self.last_scope = Some(scope);
        Ok(scope)
    }

    fn open(&mut self, tag: &Tag<'_>) -> Result<(), WriteError> {
        if tag.depth != self.stack.len() {
            return Err(WriteError::Mismatch("the part's tags do not nest as they were counted"));
        }
        open::attributes(self, tag)?;
        let declared = open::declared(self)?;
        let (ns, local) = self.ns_of(tag.name, false);
        let parent = self.stack.last();
        let role = self.role(parent.map(|f| (f.role, f.counting)), ns, local, tag.depth);
        let parent_shape = parent.map_or(0, |f| f.shape);
        let parent_def = parent.map(|f| f.def).unwrap_or_default();
        let mut frame = Frame {
            role,
            declared,
            shape: parent_shape,
            counting: false,
            numbered: None,
            def: None,
            kid: None,
            list: parent.and_then(|f| f.list),
            text_box: matches!((ns, local), (Ns::Draw, "text-box")),
            holder: false,
            leading: parent.is_some_and(|f| f.role == Role::Page)
                && matches!((ns, local), (Ns::Svg, "title" | "desc") | (Ns::Draw, "layer-set") | (Ns::Office, "forms")),
        };
        open::flat_root(self, tag, role, (ns, local), &mut frame)?;
        open::open_role(self, tag, role, parent_def, &mut frame)?;
        open::inside(self, tag, role, (ns, local), &mut frame)?;
        self.note_hrefs(&frame, ns, local)?;
        self.stack.push(frame);
        Ok(())
    }

    /// What an element is, from its parent's role and what it is called.
    fn role(&self, parent: Option<(Role, bool)>, ns: Ns, local: &str, depth: usize) -> Role {
        let Some((parent, counting)) = parent else { return if depth == 0 { Role::Root } else { Role::Other } };
        match (self.part, parent, ns, local) {
            (PartKind::Content, Role::Root, Ns::Office, "body") => Role::Body,
            (PartKind::Content, Role::Body, Ns::Office, "drawing") => Role::Drawing,
            (PartKind::Content, Role::Drawing, Ns::Draw, "page") => Role::Page,
            (PartKind::Styles, Role::Root, Ns::Office, "master-styles") => Role::MasterStyles,
            (PartKind::Styles, Role::MasterStyles, Ns::Style, "master-page") => Role::Page,
            (PartKind::Styles, Role::MasterStyles, Ns::Draw, "layer-set") => Role::LayerSet,
            (PartKind::Styles, Role::LayerSet, Ns::Draw, "layer") => Role::DocLayer,
            (_, Role::Page, Ns::Draw, "layer-set") => Role::PageLayerSet,
            (PartKind::Content, Role::Page, Ns::Office | Ns::Officeooo, "annotation") => Role::Annotation,
            (_, Role::PageLayerSet, Ns::Draw, "layer") => Role::PageLayer,
            (PartKind::Styles, Role::Root, Ns::Office, "styles") => Role::Common,
            // A line end's marker, and the gradients and hatches of `office:styles`: each is held by its name, to be told from the ones DiaCraft writes and to be taken out.
            (PartKind::Styles, Role::Common, Ns::Draw, "marker" | "gradient" | "hatch" | "stroke-dash" | "fill-image") => Role::Marker,
            (PartKind::Styles, Role::Common, Ns::Style, "style") => Role::CommonStyle,
            (_, Role::Root, Ns::Office, "font-face-decls") if self.ask.styles => Role::FontFaces,
            (_, Role::FontFaces, Ns::Style, "font-face") => Role::Face,
            (_, Role::Root, Ns::Office, "automatic-styles") if self.ask.styles => Role::AutoStyles,
            (_, Role::AutoStyles, Ns::Style, "style") => Role::Style,
            (_, Role::AutoStyles, Ns::Text, "list-style") => Role::Style,
            (_, Role::AutoStyles, Ns::Style, "page-layout") => Role::Layout,
            (_, Role::Style, Ns::Style, "graphic-properties") => Role::Props(0),
            (_, Role::Style, Ns::Style, "paragraph-properties") => Role::Props(1),
            (_, Role::Style, Ns::Style, "text-properties") => Role::Props(2),
            (_, Role::Layout, Ns::Style, "page-layout-properties") => Role::Props(3),
            _ if counting => Kind::of(ns, local).map_or(Role::Other, Role::Shape),
            _ => Role::Other,
        }
    }

    fn open_page(&mut self, tag: &Tag<'_>, frame: &mut Frame) -> Result<(), WriteError> {
        frame.counting = true;
        frame.shape = 0;
        let (scope, lead) = if self.ask.styles { (self.take_scope()?, self.lead_of(tag)) } else { (0, tag.start) };
        let text = |s: &Self, ns, local: &str| s.attr(ns, local).map(|(_, v)| v);
        let (name, master, layout, display) = if self.ask.styles {
            let name = if self.part == PartKind::Content { text(self, Ns::Draw, "name") } else { text(self, Ns::Style, "name") };
            (name, text(self, Ns::Draw, "master-page-name"), text(self, Ns::Style, "page-layout-name"), text(self, Ns::Style, "display-name"))
        } else {
            (None, None, None, None)
        };
        // The page's own declarations, for a page of the holder whose bindings the scan took: what is in force where a shape is put in it.
        let ns = if self.stack.last().is_some_and(|parent| parent.holder) {
            let mut own = Vec::new();
            own.try_reserve_exact(frame.declared.len()).map_err(|_| starved("memory for the namespace scopes of a part", own.len()))?;
            for prefix in &frame.declared {
                let uri =
                    self.bound.get(prefix).and_then(|stack| stack.last()).and_then(|b| self.uris.get(b.uri as usize)).cloned().unwrap_or_default();
                own.push((prefix.clone(), uri));
            }
            Some(own)
        } else {
            None
        };
        let page = ScanPage {
            open: (tag.start, tag.end),
            lead,
            scope,
            name,
            master,
            layout,
            display,
            close_start: tag.end,
            end: tag.end,
            empty: false,
            qname: tag.name.to_owned(),
            shapes: Vec::new(),
            first_place: None,
            ns,
            layers: Vec::new(),
            layer_sets: 0,
            annotations: Vec::new(),
            declared: frame.declared.clone(),
        };
        keep(&mut self.scan.pages, page, "memory for the pages of a part")
    }

    /// An annotation child of a page, noted when the scan was asked for the page's annotations: where its unit starts and, once it closes, where it ends.
    fn open_annotation(&mut self, tag: &Tag<'_>) -> Result<(), WriteError> {
        let at = self.scan.pages.len().saturating_sub(1);
        if !self.ask.annotation_pages.contains(&at) {
            return Ok(());
        }
        let lead = self.lead_of(tag);
        let Some(page) = self.scan.pages.last_mut() else { return Ok(()) };
        keep(&mut page.annotations, (lead, tag.end), "memory for the comments of a page")
    }

    /// A `draw:layer` of a page's layer set: noted when the scan was asked for the page's layers, the set is the page's first (the one the reader reads) and still
    /// open, and the layer is one the reader makes a `Layer` row of (a `draw:name` none of LibreOffice's five), so that the layers noted are the page's rows in their order; no
    /// more of them than the reader reads a set of.
    fn open_page_layer(&mut self, tag: &Tag<'_>) -> Result<(), WriteError> {
        let at = self.scan.pages.len().saturating_sub(1);
        if !self.ask.page_layers.contains(&at) || self.scan.pages.last().is_none_or(|p| p.layer_sets != 1) {
            return Ok(());
        }
        let Some(name) = self.attr(Ns::Draw, "name").map(|(_, v)| v) else { return Ok(()) };
        if crate::read::document::layers::PRODUCER_LAYERS.contains(&name.as_str()) {
            return Ok(());
        }
        let scope = self.take_scope()?;
        let Some(page) = self.scan.pages.last_mut() else { return Ok(()) };
        if page.layers.len() >= MOST_LAYERS {
            return Err(WriteError::Limit { what: "layers in a page's layer set", max: MOST_LAYERS as u64 });
        }
        page.layers.try_reserve(1).map_err(|_| starved("memory for the layers of a page", page.layers.len()))?;
        page.layers.push(LayerTag { open: (tag.start, tag.end), scope, name });
        Ok(())
    }

    /// Notes the largest number among the ids (`xml:id`, `draw:id`) of the form `id` and digits on the tag being scanned.
    fn note_ids(&mut self) {
        let mut best = self.scan.max_id;
        for a in &self.spans {
            let Some(name) = self.bytes.get(a.name.0..a.name.1).and_then(|n| std::str::from_utf8(n).ok()) else { continue };
            if !name.ends_with(":id") {
                continue;
            }
            let (ns, local) = self.ns_of(name, true);
            if local != "id" || !matches!(ns, Ns::Xml | Ns::Draw) {
                continue;
            }
            let value = self.bytes.get(a.value.0..a.value.1).and_then(|v| std::str::from_utf8(v).ok()).unwrap_or_default();
            if let Some(n) = value
                .strip_prefix("id")
                .filter(|d| !d.is_empty() && d.len() <= 18 && d.bytes().all(|b| b.is_ascii_digit()))
                .and_then(|d| d.parse::<u64>().ok())
            {
                best = best.max(n);
            }
        }
        self.scan.max_id = best;
    }

    /// Where the unit of the element whose start tag is `tag` starts: the blank run before it, else the tag.
    fn lead_of(&self, tag: &Tag<'_>) -> usize {
        match tag.text_before {
            Some((from, to)) if is_blank(self.bytes.get(from..to).unwrap_or_default()) => from,
            _ => tag.start,
        }
    }

    /// The attribute `local` of `ns` on the tag being scanned: where its value is and the value, references resolved.
    fn attr(&self, ns: Ns, local: &str) -> Option<((usize, usize), String)> {
        self.spans.iter().find_map(|a| {
            let name = std::str::from_utf8(self.bytes.get(a.name.0..a.name.1)?).ok()?;
            if name == "xmlns" || name.starts_with("xmlns:") {
                return None;
            }
            let (n, l) = self.ns_of(name, true);
            (n == ns && l == local).then(|| (a.value, crate::package::unescape(self.bytes.get(a.value.0..a.value.1).unwrap_or_default())))
        })
    }

    fn open_auto(&mut self, tag: &Tag<'_>) -> Result<(), WriteError> {
        let scope = self.take_scope()?;
        let qname = tag.name.to_owned();
        self.scan.auto = Some(AutoStyles { open: (tag.start, tag.end), empty: false, close_start: tag.end, end: tag.end, scope, qname, made: false });
        Ok(())
    }

    /// Where the element whose start tag is `tag` is, and the namespaces in force on it; its end is put in when it closes.
    fn held_at(&mut self, tag: &Tag<'_>) -> Result<CommonStyles, WriteError> {
        let scope = self.take_scope()?;
        Ok(CommonStyles { open: (tag.start, tag.end), empty: false, close_start: tag.end, end: tag.end, scope, qname: tag.name.to_owned() })
    }

    /// A `draw:layer` of a layer set of `office:master-styles`: noted when the set is the first, the document's, which is still open (a later set's layers are no rows of
    /// any page the document's set gives), and the layer is one the reader makes a `Layer` row of: it has a `draw:name` that is none of LibreOffice's five. So the layers
    /// noted are the rows in their order, and no more of them than the reader reads a set of.
    fn open_doc_layer(&mut self, tag: &Tag<'_>) -> Result<(), WriteError> {
        let in_first = self.scan.layer_set.as_ref().is_some_and(|h| h.close_start == h.open.1 && !h.empty && h.end == h.open.1);
        if !in_first {
            return Ok(());
        }
        let Some(name) = self.attr(Ns::Draw, "name").map(|(_, v)| v) else { return Ok(()) };
        if crate::read::document::layers::PRODUCER_LAYERS.contains(&name.as_str()) {
            return Ok(());
        }
        if self.scan.doc_layers.len() >= MOST_LAYERS {
            return Err(WriteError::Limit { what: "layers in the document's layer set", max: MOST_LAYERS as u64 });
        }
        let scope = self.take_scope()?;
        self.scan.doc_layers.try_reserve(1).map_err(|_| starved("memory for the layers of a part", self.scan.doc_layers.len()))?;
        self.scan.doc_layers.push(LayerTag { open: (tag.start, tag.end), scope, name });
        Ok(())
    }

    /// `office:styles` of `styles.xml`.
    fn open_common(&mut self, tag: &Tag<'_>) -> Result<(), WriteError> {
        let scope = self.take_scope()?;
        self.scan.common =
            Some(CommonStyles { open: (tag.start, tag.end), empty: false, close_start: tag.end, end: tag.end, scope, qname: tag.name.to_owned() });
        Ok(())
    }

    /// `office:font-face-decls`.
    fn open_fonts(&mut self, tag: &Tag<'_>) -> Result<(), WriteError> {
        let scope = self.take_scope()?;
        self.scan.fonts =
            Some(FaceDecls { open: (tag.start, tag.end), empty: false, close_start: tag.end, end: tag.end, scope, qname: tag.name.to_owned() });
        Ok(())
    }

    /// A `draw:marker` of `office:styles`: its name and the form it draws, and where its unit is.
    fn open_marker(&mut self, tag: &Tag<'_>) -> Result<(), WriteError> {
        if self.scan.markers.len() >= MOST_MARKERS {
            return Err(WriteError::Limit { what: "markers in a part", max: MOST_MARKERS as u64 });
        }
        let text = |s: &Self, ns, local: &str| s.attr(ns, local).map(|(_, v)| v);
        let name = text(self, Ns::Draw, "name").unwrap_or_default();
        let (view_box, d) = (text(self, Ns::Svg, "viewBox"), text(self, Ns::Svg, "d"));
        let (lead, end) = (self.lead_of(tag), tag.end);
        keep(&mut self.scan.markers, MarkerDef { name, view_box, d, lead, end }, "memory for the markers of a part")
    }

    /// A common `style:style` of `office:styles`: its name and family, and where its unit is.
    fn open_common_style(&mut self, tag: &Tag<'_>) -> Result<(), WriteError> {
        if self.scan.common_styles.len() >= MOST_COMMON_STYLES {
            return Err(WriteError::Limit { what: "common styles in a part", max: MOST_COMMON_STYLES as u64 });
        }
        let text = |s: &Self, ns, local: &str| s.attr(ns, local).map(|(_, v)| v).unwrap_or_default();
        let (name, family) = (text(self, Ns::Style, "name"), text(self, Ns::Style, "family"));
        let (lead, end) = (self.lead_of(tag), tag.end);
        keep(&mut self.scan.common_styles, CommonStyleDef { name, family, lead, end }, "memory for the common styles of a part")
    }

    /// Notes the markers of DiaCraft's own name that the tag being scanned names, by `draw:marker-start` or `draw:marker-end`. The values are
    /// matched as the reader reads a name, references resolved; at most 45 times 100 are kept.
    fn note_marker_refs(&mut self) {
        // The line ends, the gradient and the hatch a fill names, and the dash a line names: each of DiaCraft's own name is a definition a style may be the last to name.
        for local in ["marker-start", "marker-end", "fill-gradient-name", "fill-hatch-name", "stroke-dash", "fill-image-name"] {
            let Some((_, value)) = self.attr(Ns::Draw, local) else { continue };
            if let Some(key) = splice::styles::markers::Def::of_name(&value) {
                self.scan.marker_refs.insert(key);
            }
        }
    }

    /// A `style:font-face` of `office:font-face-decls`: its name and its family, the quotes and the white space round the family taken off.
    fn open_face(&mut self) -> Result<(), WriteError> {
        if self.scan.faces.len() >= MOST_FACES {
            return Err(WriteError::Limit { what: "font faces in a part", max: MOST_FACES as u64 });
        }
        let text = |s: &Self, ns, local: &str| s.attr(ns, local).map(|(_, v)| v);
        let name = text(self, Ns::Style, "name").unwrap_or_default();
        let family = text(self, Ns::Svg, "font-family").unwrap_or_default();
        let family = family.trim().trim_matches(|c| c == '\'' || c == '"').trim().to_owned();
        keep(&mut self.scan.faces, FaceDef { name, family }, "memory for the font faces of a part")
    }

    /// `office:body`: where a part with no `office:automatic-styles` gets one, when the scan is asked for the styles.
    fn open_body(&mut self, tag: &Tag<'_>, frame: &Frame) -> Result<(), WriteError> {
        if !self.ask.styles {
            return Ok(());
        }
        let scope = self.take_scope()?;
        self.scan.body = Some(BodyAt { start: tag.start, qname: tag.name.to_owned(), scope, declares: !frame.declared.is_empty() });
        Ok(())
    }

    /// The element that holds the pages (`office:drawing`, `office:master-styles`): the bindings in force on it, for the first one the part has. Each binding taken is
    /// a step, charged before the next. Taken on the model path, whose new shapes write the markup they kept against them, and in a save into a file that asks for it ([`Ask::holder`]); any other
    /// save into a file writes none of it, and its scan costs what it did.
    fn open_holder(&mut self, frame: &mut Frame) -> Result<(), WriteError> {
        if self.scan.scopes.holder.is_some() || !(self.work.model_path || self.ask.holder) {
            return Ok(());
        }
        let mut holder = HashMap::new();
        for (prefix, stack) in &self.bound {
            let Some(binding) = stack.last() else { continue };
            self.work.step();
            self.work.check_steps()?;
            let uri = self.uris.get(binding.uri as usize).cloned().unwrap_or_default();
            holder.try_reserve(1).map_err(|_| starved("memory for the namespace scopes of a part", holder.len()))?;
            holder.insert(prefix.clone(), uri);
        }
        self.scan.scopes.holder = Some(holder);
        frame.holder = true;
        Ok(())
    }

    /// `office:drawing`: what its start tag sees, for the pages a save puts in it (the first one the part has).
    fn open_drawing(&mut self) -> Result<(), WriteError> {
        if self.ask.styles && self.scan.drawing_scope.is_none() {
            self.scan.drawing_scope = Some(self.take_scope()?);
        }
        // The prefixes an annotation's elements are written under, the least bound to each namespace here (one look at each binding, a step each: the model path's holder has charged
        // them already, and a save into a file that writes no comment takes none).
        if self.scan.scopes.names.is_none() && (self.work.model_path || self.ask.holder_names) {
            let mut names = HolderNames::default();
            for (prefix, stack) in &self.bound {
                if !self.work.model_path {
                    self.work.step();
                    self.work.check_steps()?;
                }
                let Some(binding) = stack.last() else { continue };
                let slot = match binding.ns {
                    Ns::Office => &mut names.office,
                    Ns::Dc => &mut names.dc,
                    Ns::Meta => &mut names.meta,
                    _ => continue,
                };
                if !prefix.is_empty() && slot.as_deref().is_none_or(|have| prefix.as_str() < have) {
                    *slot = Some(prefix.clone());
                }
            }
            self.scan.scopes.names = Some(names);
        }
        Ok(())
    }

    fn open_style(&mut self, tag: &Tag<'_>, frame: &mut Frame) -> Result<(), WriteError> {
        let scope = self.take_scope()?;
        let lead = self.lead_of(tag);
        let is_list = tag.name.rsplit(':').next() == Some("list-style");
        let family = match self.attr(Ns::Style, "family").map(|(_, v)| v).as_deref() {
            _ if is_list => Fam::List,
            Some("graphic") => Fam::Graphic,
            Some("paragraph") => Fam::Paragraph,
            Some("text") => Fam::Text,
            Some("drawing-page") => Fam::DrawingPage,
            _ => Fam::Other,
        };
        let (name_value, name) = self.attr(Ns::Style, "name").unwrap_or(((0, 0), String::new()));
        if self.scan.defs.len() >= MOST_STYLES {
            return Err(WriteError::Limit { what: "automatic styles in a part", max: MOST_STYLES as u64 });
        }
        let def = StyleDef {
            family,
            qname: tag.name.to_owned(),
            name,
            name_value,
            lead,
            open: (tag.start, tag.end),
            empty: false,
            close_start: tag.end,
            end: tag.end,
            scope,
            props: [None, None, None],
        };
        frame.def = Some(self.scan.defs.len());
        keep(&mut self.scan.defs, def, "memory for the automatic styles of a part")
    }

    fn open_layout(&mut self, tag: &Tag<'_>, frame: &mut Frame) -> Result<(), WriteError> {
        let lead = self.lead_of(tag);
        let (name_value, name) = self.attr(Ns::Style, "name").unwrap_or(((0, 0), String::new()));
        let layout = LayoutDef { name, name_value, lead, empty: false, end: tag.end, props: None };
        frame.def = Some(self.scan.layouts.len());
        keep(&mut self.scan.layouts, layout, "memory for the page layouts of a part")
    }

    /// The properties element of a style (`kind` 0 to 2) or a layout (3): `holder` is the style's or layout's place.
    fn open_props(&mut self, tag: &Tag<'_>, kind: usize, holder: Option<usize>) -> Result<(), WriteError> {
        let scope = self.take_scope()?;
        let props = PropsTag { open: (tag.start, tag.end), empty: false, end: tag.end, scope };
        let Some(at) = holder else { return Ok(()) };
        if kind == 3 {
            if let Some(layout) = self.scan.layouts.get_mut(at) {
                layout.props.get_or_insert(props);
            }
        } else if let Some(slot) = self.scan.defs.get_mut(at).and_then(|d| d.props.get_mut(kind)) {
            slot.get_or_insert(props);
        }
        Ok(())
    }

    /// An element inside a shape the scan looks inside: its enhanced geometry and its paragraphs.
    fn open_kid(&mut self, tag: &Tag<'_>, ns: Ns, local: &str, frame: &mut Frame) -> Result<(), WriteError> {
        // An element inside a list item counts for it, whatever it is: an item with one child that is a paragraph is the paragraph's unit.
        if let Some(at) = self.stack.last().and_then(|f| f.kid)
            && let Some(Kid::Item { children, .. }) = self.scan.kids.get_mut(at)
        {
            *children = children.saturating_add(1);
        }
        // An element inside a title or a description: the reader does not read it as a row.
        if let Some(at) = self.stack.last().and_then(|f| f.kid)
            && let Some(Kid::Alt { plain, .. }) = self.scan.kids.get_mut(at)
        {
            *plain = false;
        }
        let kid = match (ns, local) {
            (Ns::Draw, "enhanced-geometry") => {
                let scope = self.take_scope()?;
                Kid::Geometry { open: (tag.start, tag.end), empty: false, end: tag.end, scope }
            }
            (Ns::Text, "p" | "h") => {
                let scope = self.take_scope()?;
                let lead = self.lead_of(tag);
                let item = self.stack.last().and_then(|f| f.kid).filter(|at| matches!(self.scan.kids.get(*at), Some(Kid::Item { .. })));
                Kid::Para { open: (tag.start, tag.end), empty: false, close_start: tag.end, end: tag.end, scope, lead, item, list: frame.list }
            }
            (Ns::Svg, "title" | "desc") => {
                if !self.stack.last().is_some_and(|f| matches!(f.role, Role::Shape(_))) {
                    return Ok(());
                }
                let declared_only = self.spans.iter().all(|a| self.bytes.get(a.name.0..a.name.1).is_some_and(|name| name.starts_with(b"xmlns")));
                Kid::Alt { desc: local == "desc", plain: declared_only, lead: self.lead_of(tag), end: tag.end, content: (tag.end, tag.end) }
            }
            (Ns::Draw, "glue-point") => {
                if !self.stack.last().is_some_and(|f| matches!(f.role, Role::Shape(_))) {
                    return Ok(());
                }
                let scope = self.take_scope()?;
                Kid::Glue { open: (tag.start, tag.end), lead: self.lead_of(tag), end: tag.end, scope }
            }
            (Ns::Text, "soft-page-break") => {
                if !self.stack.last().is_some_and(|f| matches!(f.role, Role::Shape(_)) || f.text_box) {
                    return Ok(());
                }
                Kid::Break { lead: self.lead_of(tag), end: tag.end }
            }
            (Ns::Text, "list-item" | "list-header") => {
                let lead = self.lead_of(tag);
                Kid::Item { lead, end: tag.end, children: 0, header: local == "list-header" }
            }
            (Ns::Text, "list") => {
                // The outermost list of the shape's text is a kid; a list in it is inside it.
                if frame.list.is_some() {
                    return Ok(());
                }
                let lead = self.lead_of(tag);
                frame.list = Some(self.scan.kids.len());
                Kid::List { lead, end: tag.end }
            }
            _ if self.stack.last().is_some_and(|f| matches!(f.role, Role::Shape(Kind::Frame))) => {
                let what = match (ns, local) {
                    (Ns::Draw, "text-box") => ChildKind::TextBox,
                    (Ns::Draw, "image") => ChildKind::Image,
                    (Ns::Draw, "object" | "object-ole" | "applet" | "plugin" | "floating-frame") | (Ns::Table, "table") => ChildKind::Object,
                    (Ns::Office, "event-listeners") => ChildKind::Listeners,
                    (Ns::Other | Ns::None, _) => ChildKind::Foreign,
                    _ => ChildKind::Schema,
                };
                Kid::Child { what, open: (tag.start, tag.end), lead: self.lead_of(tag), close_start: tag.end, end: tag.end }
            }
            _ => return Ok(()),
        };
        frame.kid = Some(self.scan.kids.len());
        keep(&mut self.scan.kids, kid, "memory for what is inside the shapes of a part")
    }

    fn open_shape(&mut self, tag: &Tag<'_>, kind: Kind, frame: &mut Frame) -> Result<(), WriteError> {
        let scope = self.take_scope()?;
        let lead = match tag.text_before {
            Some((from, to)) if is_blank(self.bytes.get(from..to).unwrap_or_default()) => from,
            _ => tag.start,
        };
        let page_at = self.scan.pages.len().saturating_sub(1);
        let Some(page) = self.scan.pages.last_mut() else { return Ok(()) };
        let shape =
            ScanShape { kids: (0, 0), kind, open: (tag.start, tag.end), close_start: tag.end, end: tag.end, lead, parent: frame.shape, scope };
        keep(&mut page.shapes, shape, "memory for the shape elements of a part")?;
        frame.shape = u32::try_from(page.shapes.len()).unwrap_or(u32::MAX);
        frame.counting = kind.holds_shapes();
        frame.numbered = Some(page_at);
        if !kind.holds_shapes() && self.ask.inside.contains(&(page_at, frame.shape)) {
            self.inside = Some(((page_at, frame.shape), u32::try_from(self.scan.kids.len()).unwrap_or(u32::MAX)));
        }
        Ok(())
    }

    /// Notes each `xlink:href` of the tag: where it is and what holds it.
    fn note_hrefs(&mut self, frame: &Frame, ns: Ns, local: &str) -> Result<(), WriteError> {
        let holder = match (ns, local) {
            (Ns::Draw, "object") => Holder::Object,
            (Ns::Draw, "object-ole") => Holder::Ole,
            (Ns::Draw, "image") => Holder::Image,
            (Ns::Draw, "fill-image" | "stroke-image") | (Ns::Style, "background-image") | (Ns::Text, "list-level-style-image") => Holder::StyleImage,
            _ => Holder::Other,
        };
        for i in 0..self.spans.len() {
            let Some(a) = self.spans.get(i).copied() else { break };
            let name = String::from_utf8_lossy(self.bytes.get(a.name.0..a.name.1).unwrap_or_default());
            if name.starts_with("xmlns") || self.ns_of(&name, true) != (Ns::Xlink, "href") {
                continue;
            }
            if self.scan.hrefs.len() >= MOST_REFERENCES {
                return Err(WriteError::Limit { what: "href attributes in a part", max: MOST_REFERENCES as u64 });
            }
            let page = (frame.shape != 0).then(|| u32::try_from(self.scan.pages.len().saturating_sub(1)).unwrap_or(u32::MAX));
            let href = crate::package::unescape(self.bytes.get(a.value.0..a.value.1).unwrap_or_default());
            keep(&mut self.scan.hrefs, HrefAt { page, shape: frame.shape, holder, href }, "memory for the references of a part")?;
        }
        Ok(())
    }

    /// The end of the properties element just closed: it is the last one opened under the style or the layout that holds it.
    fn close_props(&mut self, kind: usize, end: usize, empty: bool) {
        let props = if kind == 3 {
            self.scan.layouts.last_mut().and_then(|l| l.props.as_mut())
        } else {
            self.scan.defs.last_mut().and_then(|d| d.props.get_mut(kind)).and_then(Option::as_mut)
        };
        if let Some(p) = props
            && p.end <= p.open.1
        {
            (p.end, p.empty) = (end, empty);
        }
    }

    fn close(&mut self, tag: &Tag<'_>) {
        let Some(frame) = self.stack.pop() else { return };
        // Undo the declarations the element made: the innermost last.
        for prefix in frame.declared.iter().rev() {
            self.unbind(prefix);
        }
        let (close_start, end) = if tag.kind == TagKind::Empty { (tag.end, tag.end) } else { (tag.start, tag.end) };
        let empty = tag.kind == TagKind::Empty;
        if frame.leading
            && let Some(page) = self.scan.pages.last_mut()
            && page.shapes.is_empty()
        {
            page.first_place = Some(end);
        }
        close::roles(self, &frame, (close_start, end, empty));
        close::kid(self, &frame, (close_start, end, empty));
    }
}

/// The refusal of a scan that could not get the memory for what it keeps: an error, never the abort a `Vec` makes.
fn starved(what: &'static str, held: usize) -> WriteError {
    WriteError::Limit { what, max: held as u64 }
}

/// Appends `item` to `list`, an error and not an abort when the memory for it is not had.
fn keep<T>(list: &mut Vec<T>, item: T, what: &'static str) -> Result<(), WriteError> {
    list.try_reserve(1).map_err(|_| starved(what, list.len()))?;
    list.push(item);
    Ok(())
}

/// Whether a part that declares `version` is one of ODF 1.0 or 1.1, whose schemas lack what 1.2 added (`xml:id`, and `svg:d` and `svg:viewBox` on a
/// connector), so that a save writes none of it there. A part that declares none is read by the schemas of
/// 1.0 and 1.1 (ODF 1.2 says an absent version is 1.0 or 1.1), and one that declares a version that is not a number of the line is not written to
/// with attributes it may not have either.
pub(crate) fn is_legacy(version: Option<&str>) -> bool {
    let Some(version) = version else { return true };
    let mut numbers = version.trim().split('.');
    // "1" is 1.0; a version that is not numbers of the line is no version this save writes 1.2's attributes to.
    let major = numbers.next().and_then(|n| n.parse::<u32>().ok());
    let minor = numbers.next().map_or(Some(0), |n| n.parse::<u32>().ok());
    match (major, minor) {
        (Some(major), Some(minor)) => (major, minor) < (1, 2),
        _ => true,
    }
}

/// Whether `uri` is one of the two W3C URIs the reader reads as ODF's `fo` and `svg`.
fn is_w3c(uri: &str) -> bool {
    matches!(uri, "http://www.w3.org/1999/XSL/Format" | "http://www.w3.org/2000/svg")
}

/// Which of ODF's own namespaces a URI is, as an index of `Scanner::odf`.
fn odf_kind(uri: &str) -> Option<usize> {
    match uri {
        DRAW_URI => Some(0),
        SVG_URI => Some(1),
        FO_URI => Some(2),
        STYLE_URI => Some(3),
        TEXT_URI => Some(4),
        DIACRAFT_URI => Some(5),
        DR3D_URI => Some(6),
        _ => None,
    }
}

/// Scans the part `bytes` of kind `part` within `limits`, adding what it cost to `work`. Each pass is charged before it starts: the part's
/// bytes against [`Limits::max_write_bytes`]'s share of scanning, and each tag as it is read against the container's XML item limit.
pub(crate) fn scan_part(bytes: &[u8], part: PartKind, limits: &Limits, work: &mut WriteWork) -> Result<Scan, WriteError> {
    scan_part_asking(bytes, part, &Ask::default(), limits, work)
}

/// [`scan_part`], and what `ask` asks for besides the shape elements.
pub(crate) fn scan_part_asking(bytes: &[u8], part: PartKind, ask: &Ask, limits: &Limits, work: &mut WriteWork) -> Result<Scan, WriteError> {
    work.charge_scan(bytes.len(), limits)?;
    let mut scanner = Scanner {
        bytes,
        part,
        scan: Scan::default(),
        stack: Vec::new(),
        bound: HashMap::new(),
        odf: Default::default(),
        decls: 0,
        uris: Vec::new(),
        last_scope: None,
        used: Vec::new(),
        spans: Vec::new(),
        work,
        ask,
        inside: None,
    };
    let mut container = Work::default();
    let result = scan_tags(bytes, &limits.container.xml, &mut container, |tag| scanner.visit(tag));
    scanner.work.package.scan_events = scanner.work.package.scan_events.saturating_add(container.xml_events);
    match result {
        Ok(()) => Ok(scanner.scan),
        Err(diacraft_container::xml_scan::ScanError::Visit(e)) => Err(e),
        Err(diacraft_container::xml_scan::ScanError::Xml(e)) => {
            Err(WriteError::Original(crate::OdgError::Xml { part: part_name(part).to_owned(), error: e }))
        }
    }
}

fn part_name(part: PartKind) -> &'static str {
    match part {
        PartKind::Content => "content.xml",
        PartKind::Styles => "styles.xml",
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/markup/scan/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/markup/scan/fixtures.rs"]
mod fixtures;
