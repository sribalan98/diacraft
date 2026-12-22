//! The content check for VSDX packages: the lists ([`CANON_RULES`]) that the container's check ([`diacraft_container::canon`]) is given.
//!
//! The rules and each entry's source are `docs/diacraft-format.md` section 4: 4.2 (which parts exist, and which are XML), 4.3 (XML parts),
//! 4.4 (the lists for VSDX packages) and 4.8 (what the check does not see); each list's own documentation is on its field of [`Rules`]. The
//! lists hold no numbers, lengths or paragraphs, and `Text` is the one mixed element. Two kinds of row that other parts already say, a
//! content type given where a part had none and a page's `master` and `page` rows, are taken out before the comparison (`implied`). **The
//! check may call a re-cased part different, and never calls different content the same**: each rule that lets two spellings pass has
//! controls in `integration-tests/crates/vsdx/it/canon/` that real content in its place still differs.

mod implied;

use crate::error::{LimitKind, VsdxError};
use crate::limits::Limits;
use crate::ns::{NS_2011, NS_2012, NS_MC};
use diacraft_container::canon::{
    CanonError, ContentDiff, EmptyPart, EmptyUnder, Entry, KeyFold, Keyed, MAX_COMPARE_BYTES, MAX_COMPARE_ITEMS, Name, Placed, QKind, Qualified,
    Rules, Unordered, compare_entries,
};
use diacraft_container::{Work, XmlLimits};
use diacraft_opc::name::fold;
use diacraft_opc::{CONTENT_TYPES_ITEM, Package};

/// The namespace of `[Content_Types].xml` (ECMA-376 Part 2, 10.1.2).
const NS_TYPES: &str = "http://schemas.openxmlformats.org/package/2006/content-types";
/// The namespace of a relationships part (ECMA-376 Part 2, 9.3).
const NS_RELS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";

const CELL_KEY: &[Name] = &[attr("N")];
const EXTENSION: &[Name] = &[attr("Extension")];
const PART_NAME: &[Name] = &[attr("PartName")];
const ID: &[Name] = &[attr("Id")];
/// The schema instance namespace, whose `type` names a type by a prefixed name (`xsi:type="dcterms:W3CDTF"`).
const NS_XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";

/// The attributes that say which thing an element is, among its siblings (`Rules::identified_by`): `ID` (a shape, a page, a master, a style sheet), `N` and `IX`
/// (a section's name and index, a row's index), `NameU` and `Name` (a page, a master). A rule of this format that chooses **what sets the children of one parent side by side**, and
/// never what makes two of them the same: a shape put in, taken out or written in another order is one difference, and the shapes after it are still compared with their own, in
/// depth (`R13` of the pages and shapes spec: shapes are the drawing's order, so an order is still a difference); every pair is compared in full.
const IDENTIFIED_BY: &[Name] = &[attr("ID"), attr("N"), attr("IX"), attr("NameU"), attr("Name")];

/// The lists of the content check for VSDX: `docs/diacraft-format.md` 4.4 gives each entry and its source. `Section` is not keyed: a sheet's sections
/// are a list in the order the reader found them (`Sheet::sections`), which the model writers keep, so a section's place survives a trip; a writer shown
/// to reorder them would make the entry `Section` by `N` and `IX`, with that case as its source.
pub const CANON_RULES: Rules = Rules {
    keyed: &[
        Keyed { child: Name { ns: NS_2012, local: "Cell" }, key: CELL_KEY, fold: KeyFold::Exact },
        Keyed { child: Name { ns: NS_2011, local: "Cell" }, key: CELL_KEY, fold: KeyFold::Exact },
        Keyed { child: Name { ns: "", local: "Cell" }, key: CELL_KEY, fold: KeyFold::Exact },
        Keyed { child: Name { ns: NS_TYPES, local: "Default" }, key: EXTENSION, fold: KeyFold::AsciiCase },
        Keyed { child: Name { ns: NS_TYPES, local: "Override" }, key: PART_NAME, fold: KeyFold::PartName },
        Keyed { child: Name { ns: NS_RELS, local: "Relationship" }, key: ID, fold: KeyFold::Exact },
    ],
    numbers: &[],
    lengths: &[],
    qnames: &[
        Qualified { attr: Name { ns: NS_XSI, local: "type" }, on: None, kind: QKind::QNames },
        Qualified { attr: Name { ns: NS_MC, local: "Ignorable" }, on: None, kind: QKind::Prefixes },
        Qualified { attr: Name { ns: NS_MC, local: "MustUnderstand" }, on: None, kind: QKind::Prefixes },
        Qualified { attr: Name { ns: NS_MC, local: "ProcessContent" }, on: None, kind: QKind::QNames },
        Qualified { attr: attr("Requires"), on: Some(Name { ns: NS_MC, local: "Choice" }), kind: QKind::Prefixes },
    ],
    paragraphs: &[],
    exact_text: &[Name { ns: NS_2012, local: "Text" }, Name { ns: NS_2011, local: "Text" }, Name { ns: "", local: "Text" }],
    // `docs/diacraft-format.md` 4.4 and 4.7: these containers, empty, are the same as absent, and only under their parents.
    absent_when_empty: &[],
    absent_when_empty_under: EMPTY_CONTAINERS,
    unordered: &[
        Unordered { parent: Name { ns: NS_2012, local: "Shape" }, children: &SHAPE_CHILDREN_2012 },
        Unordered { parent: Name { ns: NS_2011, local: "Shape" }, children: &SHAPE_CHILDREN_2011 },
        Unordered { parent: Name { ns: "", local: "Shape" }, children: &SHAPE_CHILDREN_NONE },
    ],
    // A relationships part, by its name, that holds no row; no other part.
    parts_absent_when_empty: &[EmptyPart {
        named: diacraft_opc::name::is_rels_part,
        root: Name { ns: NS_RELS, local: "Relationships" },
        children: &[],
    }],
    ignored_attributes: &[],
    ignored_children: &[],
    ignored_when_extra: &[],
    twinned: &[],
    free_names: &[],
    // Class F7: a `Row` with no `IX` has the count of the rows before it.
    placed: &[placed(NS_2012), placed(NS_2011), placed("")],
    identified_by: IDENTIFIED_BY,
    doctype_parts: &[],
};

/// The sections whose rows are keyed by `IX`, and the ones keyed by `N` (`diacraft_doc::keying`, which the reader finds a row by: a test holds the two together).
const INDEXED_SECTIONS: &[&str] =
    &["Character", "Field", "FillGradient", "Geometry", "Layer", "LineGradient", "Paragraph", "Reviewer", "Scratch", "Tabs"];

const NAMED_SECTIONS: &[&str] = &["User", "Property", "Actions", "Control", "Hyperlink", "ActionTag"];

/// The containers of the document part's root that are the same as absent when empty, in the namespaces a part can be written in: the reader
/// reads a child of any of the three under a root of any of them, so each parent below holds the children of all three.
const DOCUMENT_CONTAINERS: &[Name] = &[
    Name { ns: NS_2012, local: "Colors" },
    Name { ns: NS_2012, local: "FaceNames" },
    Name { ns: NS_2012, local: "StyleSheets" },
    Name { ns: NS_2012, local: "DocumentSheet" },
    Name { ns: NS_2011, local: "Colors" },
    Name { ns: NS_2011, local: "FaceNames" },
    Name { ns: NS_2011, local: "StyleSheets" },
    Name { ns: NS_2011, local: "DocumentSheet" },
    Name { ns: "", local: "Colors" },
    Name { ns: "", local: "FaceNames" },
    Name { ns: "", local: "StyleSheets" },
    Name { ns: "", local: "DocumentSheet" },
];

/// The containers of a page's or a master's root.
const PART_CONTAINERS: &[Name] = &[
    Name { ns: NS_2012, local: "Connects" },
    Name { ns: NS_2012, local: "Shapes" },
    Name { ns: NS_2011, local: "Connects" },
    Name { ns: NS_2011, local: "Shapes" },
    Name { ns: "", local: "Connects" },
    Name { ns: "", local: "Shapes" },
];

/// The container of a group's `Shape`.
const GROUP_CONTAINERS: &[Name] = &[Name { ns: NS_2012, local: "Shapes" }, Name { ns: NS_2011, local: "Shapes" }, Name { ns: "", local: "Shapes" }];

/// Each parent of the containers, in each namespace, with the containers it may hold empty.
const EMPTY_CONTAINERS: &[EmptyUnder] = &[
    EmptyUnder { parent: Name { ns: NS_2012, local: "VisioDocument" }, children: DOCUMENT_CONTAINERS },
    EmptyUnder { parent: Name { ns: NS_2011, local: "VisioDocument" }, children: DOCUMENT_CONTAINERS },
    EmptyUnder { parent: Name { ns: "", local: "VisioDocument" }, children: DOCUMENT_CONTAINERS },
    EmptyUnder { parent: Name { ns: NS_2012, local: "PageContents" }, children: PART_CONTAINERS },
    EmptyUnder { parent: Name { ns: NS_2011, local: "PageContents" }, children: PART_CONTAINERS },
    EmptyUnder { parent: Name { ns: "", local: "PageContents" }, children: PART_CONTAINERS },
    EmptyUnder { parent: Name { ns: NS_2012, local: "MasterContents" }, children: PART_CONTAINERS },
    EmptyUnder { parent: Name { ns: NS_2011, local: "MasterContents" }, children: PART_CONTAINERS },
    EmptyUnder { parent: Name { ns: "", local: "MasterContents" }, children: PART_CONTAINERS },
    EmptyUnder { parent: Name { ns: NS_2012, local: "Shape" }, children: GROUP_CONTAINERS },
    EmptyUnder { parent: Name { ns: NS_2011, local: "Shape" }, children: GROUP_CONTAINERS },
    EmptyUnder { parent: Name { ns: "", local: "Shape" }, children: GROUP_CONTAINERS },
];

const SHAPE_CHILDREN_2012: [Name; 3] = shape_children(NS_2012);
const SHAPE_CHILDREN_2011: [Name; 3] = shape_children(NS_2011);
const SHAPE_CHILDREN_NONE: [Name; 3] = shape_children("");

/// An attribute of no namespace.
const fn attr(local: &'static str) -> Name {
    Name { ns: "", local }
}

/// The rule for `IX` in one namespace (class F7; an absent `IX` is the count of the rows before the row).
const fn placed(ns: &'static str) -> Placed {
    Placed {
        parent: Name { ns, local: "Section" },
        kind: attr("N"),
        child: Name { ns, local: "Row" },
        place: attr("IX"),
        named_by: attr("N"),
        always: INDEXED_SECTIONS,
        never: NAMED_SECTIONS,
    }
}

/// A shape's children whose order among themselves is no content: the sections, the text and the foreign data, in one namespace.
const fn shape_children(ns: &'static str) -> [Name; 3] {
    [Name { ns, local: "Section" }, Name { ns, local: "Text" }, Name { ns, local: "ForeignData" }]
}

/// Whether a part is XML by its content type (or its name, when it has none), as `docs/diacraft-format.md` 4.2 says: a type that ends in `xml` and
/// does not start with `image/` (a picture is bytes, `image/svg+xml` too), or, with no type, a name that ends in `.rels`.
fn is_xml(package: &Package, name: &str) -> bool {
    match package.content_type(name) {
        Some(content_type) => {
            let kind = content_type.split(';').next().unwrap_or_default().trim().to_ascii_lowercase();
            kind.ends_with("xml") && !kind.starts_with("image/")
        }
        None => name.to_ascii_lowercase().ends_with(".rels"),
    }
}

/// The parts of a package as the check sees them: the content types stream, which is no part, and each part. What [`implied`] took out of the stream or of a part
/// (`adjusted`) is what the check sees in its place.
fn entries_of<'a>(package: &'a Package, adjusted: &'a implied::Adjusted) -> Vec<Entry<'a>> {
    let types = adjusted.content_types.as_deref().unwrap_or_else(|| package.content_types_bytes());
    let mut entries = vec![Entry { name: CONTENT_TYPES_ITEM, xml: true, bytes: types }];
    for name in package.parts() {
        if let Some(bytes) = package.part(name) {
            let bytes = if adjusted.parts.is_empty() { bytes } else { adjusted.parts.get(&fold(name)).map_or(bytes, Vec::as_slice) };
            entries.push(Entry { name, xml: is_xml(package, name), bytes });
        }
    }
    entries
}

/// Whether the packages in `a` and `b` have the same content, or what differs: each is read with `limits.opc` (so a package that cannot be
/// read is an error, with its class), then compared by [`CANON_RULES`]. `shown` of the answer lists the first 200 differences, with the
/// part and a path of element names and positions, and no name a person chose.
pub fn compare_content(a: &[u8], b: &[u8], limits: &Limits) -> Result<ContentDiff, VsdxError> {
    compare_content_counted(a, b, limits, &mut Work::default())
}

/// [`compare_content`], and what the comparison cost is added to `work`: `canon_steps` and `canon_bytes`, and `xml_events` for the parts
/// read, for the tests that hold a cost to a count.
pub fn compare_content_counted(a: &[u8], b: &[u8], limits: &Limits, work: &mut Work) -> Result<ContentDiff, VsdxError> {
    // Each package may inflate to half of what a comparison holds: the refusal is the container's, from the sizes the archive states, before
    // anything is inflated.
    let mut opc = limits.opc.clone();
    opc.max_package_bytes = opc.max_package_bytes.min(MAX_COMPARE_BYTES / 2);
    let (pa, pb) = (Package::read(a, &opc)?, Package::read(b, &opc)?);
    // What each package's own parts imply and the other lacks is taken out of its copy first (classes F3 and F4).
    let xml = XmlLimits { max_nodes: limits.opc.xml.max_nodes.min(MAX_COMPARE_ITEMS), ..limits.opc.xml.clone() };
    let (adjusted_a, adjusted_b) = implied::adjust(&pa, &pb, &xml, work);
    let (ea, eb) = (entries_of(&pa, &adjusted_a), entries_of(&pb, &adjusted_b));
    compare_entries(&ea, &eb, true, &CANON_RULES, &limits.opc.xml, work).map_err(|error| match error {
        CanonError::Xml { part, error } => VsdxError::Xml { part, error },
        CanonError::TooLarge { limit, .. } => VsdxError::Limit { kind: LimitKind::XmlBytes, max: limit },
        // An attribute whose value, read through the namespaces in scope, is longer than the limit: the XML error of its kind, naming the part.
        CanonError::Values { part, limit } => {
            VsdxError::Xml { part, error: diacraft_opc::XmlError::AttributeTooLarge { limit: usize::try_from(limit).unwrap_or(usize::MAX) } }
        }
    })
}
