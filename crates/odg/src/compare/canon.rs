//! The content check for OpenDocument drawings: the lists the container's check ([`diacraft_container::canon`]) is given for two `.odg` packages
//! ([`CANON_RULES`]), and the comparison of a flat `.fodg` with a package or with another flat file, as the one flat document each side reads as.
//!
//! The rules and their sources are `docs/diacraft-format.md` section 4: the lists in 4.5, a package against a flat file in 4.6, empty containers in
//! 4.7, and the checker's limits and what it does not see in 4.8. Each list's constant below names its source again. The container applies the lists;
//! this crate applies the manifest's rows itself ([`derived_rows`], to each side's manifest before the entries are compared), and builds the flat
//! document of a package ([`package_document`]) and of a flat file ([`flat_document`]). What a comparison costs is on [`compare_content_counted`].

mod added;
mod faces;
mod package;
mod pictures;
mod scopes;
mod side;

use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};

use diacraft_container::canon::{
    CanonError, ContentDiff, Definition, EmptyPart, EmptyUnder, Entry, FreeNames, IgnoredUnder, KeyFold, Keyed, MAX_COMPARE_BYTES, MAX_COMPARE_ITEMS,
    Name, ODF_TEXT_NAMESPACE, Reference, Rules, Takes, Twin, Unordered, compare_entries, part_holds_nothing,
};
use diacraft_container::limits::XML_DEPTH_CEILING;
use diacraft_container::xml::{self, El, Node, ParseOptions, XmlError, write_element};
use diacraft_container::{ContainerError, Work};

use crate::error::{LimitKind, OdgError};
use crate::limits::Limits;
use crate::ns::{DC, DRAW, FO, MANIFEST, META, OFFICE, PRESENTATION, STYLE, SVG, XML};
use crate::package::flat::Form;
use crate::package::{Inflate, Package, percent_decode, read_package};
use added::Added;
use faces::Faces;
use pictures::Pictures;
use scopes::Scopes;
use side::Side;

const FO_W3C: &str = "http://www.w3.org/1999/XSL/Format";
const SVG_W3C: &str = "http://www.w3.org/2000/svg";
const XLINK: &str = "http://www.w3.org/1999/xlink";
const TABLE: &str = "urn:oasis:names:tc:opendocument:xmlns:table:1.0";
const CONFIG: &str = "urn:oasis:names:tc:opendocument:xmlns:config:1.0";

const FULL_PATH: &[Name] = &[name(MANIFEST, "full-path")];
const STYLE_KEY: &[Name] = &[name(STYLE, "family"), name(STYLE, "name")];
const STYLE_NAME: &[Name] = &[name(STYLE, "name")];
const DRAW_NAME: &[Name] = &[name(DRAW, "name")];

/// The length attributes the writer respells, each under every namespace the format spells it in: the ODF 1.4 `fo` and `svg`, and the pre-standard
/// W3C ones. They are [`Rules::lengths`], read as ODF reads a length, and never [`Rules::numbers`].
/// The writers that respell them: `write/elements/frame.rs` and `write/elements/shapes.rs` (a frame, a centre form, a line's ends),
/// `write/styling/stylemap.rs` (`LineWeight`, the text margins, the page), `write/splice/styles/markers.rs` (a line end's width),
/// `write/paragraphs/runs.rs` and `write/paragraphs/text.rs` (indents, spacing, sizes).
const LENGTH_ATTRIBUTES: &[Name] = &[
    name(SVG, "x"),
    name(SVG_W3C, "x"),
    name(SVG, "y"),
    name(SVG_W3C, "y"),
    name(SVG, "width"),
    name(SVG_W3C, "width"),
    name(SVG, "height"),
    name(SVG_W3C, "height"),
    name(SVG, "x1"),
    name(SVG_W3C, "x1"),
    name(SVG, "y1"),
    name(SVG_W3C, "y1"),
    name(SVG, "x2"),
    name(SVG_W3C, "x2"),
    name(SVG, "y2"),
    name(SVG_W3C, "y2"),
    name(SVG, "cx"),
    name(SVG_W3C, "cx"),
    name(SVG, "cy"),
    name(SVG_W3C, "cy"),
    name(SVG, "r"),
    name(SVG_W3C, "r"),
    name(SVG, "rx"),
    name(SVG_W3C, "rx"),
    name(SVG, "ry"),
    name(SVG_W3C, "ry"),
    name(SVG, "stroke-width"),
    name(SVG_W3C, "stroke-width"),
    name(DRAW, "marker-start-width"),
    name(DRAW, "marker-end-width"),
    // The percentages the odg notes list and the dash's lengths, which may be percentages of the stroke width: a
    // percentage is a decimal number directly followed by `%`, so `75%` is `75.0%` and is not `76%`.
    name(DRAW, "opacity"),
    name(DRAW, "shadow-opacity"),
    name(STYLE, "text-scale"),
    name(STYLE, "text-position"),
    name(DRAW, "start-intensity"),
    name(DRAW, "end-intensity"),
    name(DRAW, "border"),
    name(DRAW, "cx"),
    name(DRAW, "cy"),
    name(DRAW, "dots1-length"),
    name(DRAW, "dots2-length"),
    name(DRAW, "distance"),
    name(FO, "padding-top"),
    name(FO_W3C, "padding-top"),
    name(FO, "padding-bottom"),
    name(FO_W3C, "padding-bottom"),
    name(FO, "padding-left"),
    name(FO_W3C, "padding-left"),
    name(FO, "padding-right"),
    name(FO_W3C, "padding-right"),
    name(FO, "margin-left"),
    name(FO_W3C, "margin-left"),
    name(FO, "margin-right"),
    name(FO_W3C, "margin-right"),
    name(FO, "margin-top"),
    name(FO_W3C, "margin-top"),
    name(FO, "margin-bottom"),
    name(FO_W3C, "margin-bottom"),
    name(FO, "text-indent"),
    name(FO_W3C, "text-indent"),
    name(FO, "line-height"),
    name(FO_W3C, "line-height"),
    name(FO, "letter-spacing"),
    name(FO_W3C, "letter-spacing"),
    name(FO, "font-size"),
    name(FO_W3C, "font-size"),
    name(FO, "page-width"),
    name(FO_W3C, "page-width"),
    name(FO, "page-height"),
    name(FO_W3C, "page-height"),
];

/// The attributes that hold a number or a percentage (`svg:stroke-opacity`: "a number from 0 to 1, or a percentage"), under both namespaces: the
/// looser reading of [`Rules::numbers`], in which `0.5` is `0.50` and `75%` is `75.0%`, and the unit must be the same.
const NUMBER_ATTRIBUTES: &[Name] = &[name(SVG, "stroke-opacity"), name(SVG_W3C, "stroke-opacity")];

/// The six containers of a drawing that are the same as none when they are empty (`docs/diacraft-format.md` 4.7), in the office namespace.
/// `office:settings` is not one of them (ODF wants at least one set of settings in it), nor is the body. The container applies the rule where a
/// part's children are built (`Rules::absent_when_empty`), so it holds between two packages, a package and a flat file, and two flat files; a joined
/// container that is still empty is then an absent one, and a name repeated among one element's children is left out only when every copy is empty.
/// The tests are `integration-tests/crates/odg/it/compare/canon_empty.rs`.
const EMPTY_CONTAINERS: &[Name] = &[
    name(OFFICE, "meta"),
    name(OFFICE, "scripts"),
    name(OFFICE, "font-face-decls"),
    name(OFFICE, "styles"),
    name(OFFICE, "automatic-styles"),
    name(OFFICE, "master-styles"),
];

/// The attributes that count as nothing wherever they stand: `office:version`, on the root of every part and of a flat
/// document, and `manifest:version`, on the manifest's root and on its rows (the root row says the version of the document, an embedded object's row the version of the object). A writer
/// of the model says the one version it writes, which is no fact about the drawing.
const IGNORED_ATTRIBUTES: &[Name] = &[name(OFFICE, "version"), name(MANIFEST, "version")];

/// The fields of `office:meta`, in the order of the schema (the metadata elements of ODF 1.4 Part 3; `office:meta` is an interleave there): the order a document writes them in is no content, and the copies of one field are
/// in the order written (the keywords are a list; the user-defined fields are compared as they stand). A child that is none of these keeps its place among the others. `meta:generator`
/// is among them for the form's sake and is no content ([`IGNORED_CHILDREN`]).
const META_FIELDS: &[Name] = &[
    name(META, "generator"),
    name(DC, "title"),
    name(DC, "description"),
    name(DC, "subject"),
    name(META, "keyword"),
    name(META, "initial-creator"),
    name(DC, "creator"),
    name(META, "printed-by"),
    name(META, "creation-date"),
    name(DC, "date"),
    name(META, "print-date"),
    name(META, "template"),
    name(META, "auto-reload"),
    name(META, "hyperlink-behaviour"),
    name(DC, "language"),
    name(META, "editing-cycles"),
    name(META, "editing-duration"),
    name(META, "document-statistic"),
    name(META, "user-defined"),
];

const META_UNORDERED: &[Unordered] = &[Unordered { parent: name(OFFICE, "meta"), children: META_FIELDS }];

/// The children that count as nothing under their parent: the generator of `office:meta`, which is the name of the program that wrote the file (`meta:generator`, one of
/// the metadata elements of ODF 1.4 Part 3). A writer of the model says its own, and a `meta.xml` that holds only a generator holds nothing else.
const IGNORED_CHILDREN: &[IgnoredUnder] = &[IgnoredUnder { parent: name(OFFICE, "meta"), children: &[name(META, "generator")] }];

const STYLE_FAMILY: Name = name(STYLE, "family");
const NUMBER: &str = "urn:oasis:names:tc:opendocument:xmlns:datastyle:1.0";

const GRAPHIC: &[Takes] = &[style_of("graphic")];
const PARAGRAPH: &[Takes] = &[style_of("paragraph")];
const TEXT_STYLE: &[Takes] = &[style_of("text")];
const DRAWING_PAGE: &[Takes] = &[style_of("drawing-page")];
const PRESENTATION_STYLE: &[Takes] = &[style_of("presentation")];
const SECTION_STYLE: &[Takes] = &[style_of("section")];
const RUBY_STYLE: &[Takes] = &[style_of("ruby")];
const LIST_STYLE: &[Takes] = &[Takes { element: name(ODF_TEXT_NAMESPACE, "list-style"), family: "" }];
const PAGE_LAYOUT: &[Takes] = &[Takes { element: name(STYLE, "page-layout"), family: "" }];

/// The seven data styles, which share one family of names: a name that two of them hold is not told.
const DATA_STYLES: &[Takes] = &[
    Takes { element: name(NUMBER, "number-style"), family: "" },
    Takes { element: name(NUMBER, "currency-style"), family: "" },
    Takes { element: name(NUMBER, "percentage-style"), family: "" },
    Takes { element: name(NUMBER, "date-style"), family: "" },
    Takes { element: name(NUMBER, "time-style"), family: "" },
    Takes { element: name(NUMBER, "boolean-style"), family: "" },
    Takes { element: name(NUMBER, "text-style"), family: "" },
];

const NUM_LIST_FORMAT: &[Takes] = &[Takes { element: name(NUMBER, "num-list-format"), family: "" }];

/// The names that are free ("producers may name automatic styles freely"): the automatic styles of a part or of a flat document, which are
/// the children of its one `office:automatic-styles`, and the references to them. A common style's name is kept: only `office:automatic-styles` is a container of free names.
///
/// - **Definitions**: `style:style` (named by `style:name` and told by `style:family`), `text:list-style`, `style:page-layout`, the seven data styles of `number:` and
///   `number:num-list-format` (each named by `style:name`, and a reference names it by that name and nothing else).
/// - **References from the document**, each by the attribute and the element it is read on, and the family of style it asks for (ODF 1.4 Part 3, the part the attribute is defined in, as
///   checked them against the schema): `draw:style-name` asks a drawing-page style of `draw:page`, `style:master-page`, `presentation:notes` and
///   `style:handout-master`, and a graphic style of any other element; `presentation:style-name` a presentation style; `draw:text-style-name` a paragraph style; `text:style-name` a
///   paragraph style of `text:p` and `text:h`, a text style of `text:span` and `text:a`, a list style of `text:list`, a section style of `text:section` and a ruby style of `text:ruby`;
///   `text:visited-style-name` a text style of `text:a`; `text:cond-style-name` a paragraph style of `text:p` and `text:h`; `style:page-layout-name` a page layout of `style:master-page`,
///   `presentation:notes` and `style:handout-master`; the lists of names `text:class-names` (paragraph styles of `text:p` and `text:h`, text styles of `text:span`), `draw:class-names`
///   (graphic styles) and `presentation:class-names` (presentation styles), each name read on its own. A reference that asks for a family no definition of the name has is not a reference
///   to it.
/// - **References from one definition to another**: `style:list-style-name` of a `style:style` asks a list style; `style:data-style-name` and
///   `style:percentage-data-style-name` a data style; `text:style-name` of a list level (`text:list-level-style-bullet`, `text:list-level-style-number`) and of
///   `text:outline-level-style` a text style; `style:num-list-format-name` of a `text:list-level-style-number` a `number:num-list-format`. A chain of them is resolved to the content at its
///   end; a circle, and a chain of more than 64, are compared as written. **`style:parent-style-name` is not one**: the parent of a style is a common style (§19.510), and
///   `style:next-style-name` names a common style as well.
/// - **Not read**: a reference of an element no entry lists, and anything inside an embedded `office:document` (its names are its own).
const FREE_NAMES: &[FreeNames] = &[FreeNames {
    container: name(OFFICE, "automatic-styles"),
    definitions: &[
        Definition { element: name(STYLE, "style"), family: Some(STYLE_FAMILY) },
        Definition { element: name(ODF_TEXT_NAMESPACE, "list-style"), family: None },
        Definition { element: name(STYLE, "page-layout"), family: None },
        Definition { element: name(NUMBER, "number-style"), family: None },
        Definition { element: name(NUMBER, "currency-style"), family: None },
        Definition { element: name(NUMBER, "percentage-style"), family: None },
        Definition { element: name(NUMBER, "date-style"), family: None },
        Definition { element: name(NUMBER, "time-style"), family: None },
        Definition { element: name(NUMBER, "boolean-style"), family: None },
        Definition { element: name(NUMBER, "text-style"), family: None },
        Definition { element: name(NUMBER, "num-list-format"), family: None },
    ],
    name: name(STYLE, "name"),
    references: &[
        asks(name(DRAW, "style-name"), Some(name(DRAW, "page")), DRAWING_PAGE),
        asks(name(DRAW, "style-name"), Some(name(STYLE, "master-page")), DRAWING_PAGE),
        asks(name(DRAW, "style-name"), Some(name(PRESENTATION, "notes")), DRAWING_PAGE),
        asks(name(DRAW, "style-name"), Some(name(STYLE, "handout-master")), DRAWING_PAGE),
        asks(name(DRAW, "style-name"), None, GRAPHIC),
        asks(name(PRESENTATION, "style-name"), None, PRESENTATION_STYLE),
        asks(name(DRAW, "text-style-name"), None, PARAGRAPH),
        asks(name(ODF_TEXT_NAMESPACE, "style-name"), Some(name(ODF_TEXT_NAMESPACE, "p")), PARAGRAPH),
        asks(name(ODF_TEXT_NAMESPACE, "style-name"), Some(name(ODF_TEXT_NAMESPACE, "h")), PARAGRAPH),
        asks(name(ODF_TEXT_NAMESPACE, "style-name"), Some(name(ODF_TEXT_NAMESPACE, "span")), TEXT_STYLE),
        asks(name(ODF_TEXT_NAMESPACE, "style-name"), Some(name(ODF_TEXT_NAMESPACE, "a")), TEXT_STYLE),
        asks(name(ODF_TEXT_NAMESPACE, "style-name"), Some(name(ODF_TEXT_NAMESPACE, "list")), LIST_STYLE),
        asks(name(ODF_TEXT_NAMESPACE, "style-name"), Some(name(ODF_TEXT_NAMESPACE, "section")), SECTION_STYLE),
        asks(name(ODF_TEXT_NAMESPACE, "style-name"), Some(name(ODF_TEXT_NAMESPACE, "ruby")), RUBY_STYLE),
        asks(name(ODF_TEXT_NAMESPACE, "visited-style-name"), Some(name(ODF_TEXT_NAMESPACE, "a")), TEXT_STYLE),
        asks(name(ODF_TEXT_NAMESPACE, "cond-style-name"), Some(name(ODF_TEXT_NAMESPACE, "p")), PARAGRAPH),
        asks(name(ODF_TEXT_NAMESPACE, "cond-style-name"), Some(name(ODF_TEXT_NAMESPACE, "h")), PARAGRAPH),
        asks_for_a_list(name(ODF_TEXT_NAMESPACE, "class-names"), Some(name(ODF_TEXT_NAMESPACE, "p")), PARAGRAPH),
        asks_for_a_list(name(ODF_TEXT_NAMESPACE, "class-names"), Some(name(ODF_TEXT_NAMESPACE, "h")), PARAGRAPH),
        asks_for_a_list(name(ODF_TEXT_NAMESPACE, "class-names"), Some(name(ODF_TEXT_NAMESPACE, "span")), TEXT_STYLE),
        asks_for_a_list(name(DRAW, "class-names"), None, GRAPHIC),
        asks_for_a_list(name(PRESENTATION, "class-names"), None, PRESENTATION_STYLE),
        asks(name(STYLE, "page-layout-name"), Some(name(STYLE, "master-page")), PAGE_LAYOUT),
        asks(name(STYLE, "page-layout-name"), Some(name(PRESENTATION, "notes")), PAGE_LAYOUT),
        asks(name(STYLE, "page-layout-name"), Some(name(STYLE, "handout-master")), PAGE_LAYOUT),
    ],
    definition_references: &[
        asks(name(STYLE, "list-style-name"), Some(name(STYLE, "style")), LIST_STYLE),
        asks(name(STYLE, "data-style-name"), Some(name(STYLE, "style")), DATA_STYLES),
        asks(name(STYLE, "percentage-data-style-name"), Some(name(STYLE, "style")), DATA_STYLES),
        asks(name(ODF_TEXT_NAMESPACE, "style-name"), Some(name(ODF_TEXT_NAMESPACE, "list-level-style-bullet")), TEXT_STYLE),
        asks(name(ODF_TEXT_NAMESPACE, "style-name"), Some(name(ODF_TEXT_NAMESPACE, "list-level-style-number")), TEXT_STYLE),
        asks(name(ODF_TEXT_NAMESPACE, "style-name"), Some(name(ODF_TEXT_NAMESPACE, "outline-level-style")), TEXT_STYLE),
        asks(name(STYLE, "num-list-format-name"), Some(name(ODF_TEXT_NAMESPACE, "list-level-style-number")), NUM_LIST_FORMAT),
    ],
    scopes: &[name(OFFICE, "document")],
}];

/// The namespaces whose attributes and elements count as nothing when only the written file has them: DiaCraft's own extension, which a writer of the model adds to what
/// it writes.
const EXTRA_MARKUP: &[&str] = &[crate::ext::names::URN];

/// The attributes that say again what another attribute of their element says, in the form ODF 1.2 and later take (`Rules::twinned`): an `xml:id` beside a `draw:id` of the
/// same value. Source: ODF 1.4 Part 3 (`draw:id` is deprecated in favour of `xml:id`, and the schema takes it only beside one), and ODF 1.0 and 1.1, which have no `xml:id` and
/// say an id by `draw:id` alone, so that a writer that raises the version to 1.4 adds it. It counts as nothing only in the written file (the check is oriented by it).
const TWINNED: &[Twin] = &[Twin { attr: name(XML, "id"), with: name(DRAW, "id") }];

/// The parts that are the same as no part when they hold nothing: a `settings.xml` whose root holds nothing but an `office:settings` that
/// holds nothing, and a `meta.xml` whose root holds nothing but an `office:meta` that holds nothing (`office:version` counting as nothing in both). A part of either name that holds a
/// setting or a property is the part it is.
const EMPTY_PARTS: &[EmptyPart] = &[
    EmptyPart { named: is_settings_part, root: name(OFFICE, "document-settings"), children: &[name(OFFICE, "settings")] },
    EmptyPart { named: is_meta_part, root: name(OFFICE, "document-meta"), children: &[name(OFFICE, "meta")] },
];

/// An `office:settings` that holds nothing, under the root of a flat document (and of the document a package is read into to be compared with one): the same as none, as an empty
/// `settings.xml` is no `settings.xml`. Under any other parent it is the element it is.
const EMPTY_UNDER: &[EmptyUnder] = &[EmptyUnder { parent: name(OFFICE, "document"), children: &[name(OFFICE, "settings")] }];

/// The elements whose white space is ODF's paragraph rule.
const PARAGRAPH_ELEMENTS: &[Name] = &[name(ODF_TEXT_NAMESPACE, "p"), name(ODF_TEXT_NAMESPACE, "h"), name(ODF_TEXT_NAMESPACE, "span")];

/// Mixed content that is not a paragraph element: blank text is never ignored in it.
const EXACT_INLINE: &[Name] = &[
    name(ODF_TEXT_NAMESPACE, "a"),
    name(ODF_TEXT_NAMESPACE, "meta"),
    name(ODF_TEXT_NAMESPACE, "meta-field"),
    name(ODF_TEXT_NAMESPACE, "ruby-base"),
    name(ODF_TEXT_NAMESPACE, "execute-macro"),
];

/// The attributes that say which thing an element is, among its siblings (`Rules::identified_by`): the name of a page, a layer, a shape or a table (`draw:name`,
/// `table:name`), the identifier of a shape or a glue point (`draw:id`, `xml:id`), the name of a master page, a page layout, a list style or a setting (`style:name`,
/// `config:name`) and the family of a default style (`style:family`). Source: ODF 1.4 Part 3, where each names the one thing among its siblings that an element is (a drawing's
/// `draw:name`, `draw:id`, `xml:id`; the style families; `style:name`; a setting's `config:name`), and the rules of that a style, a face and a named
/// definition are found by their names. They are what the check sets the children of one parent side by side by (a child put in or taken out is then one difference), and
/// never what two children are the same by: every pair is compared in full.
const IDENTIFIED_BY: &[Name] =
    &[name(DRAW, "name"), name(DRAW, "id"), name(XML, "id"), name(STYLE, "name"), name(STYLE, "family"), name(TABLE, "name"), name(CONFIG, "name")];

/// The lists of the content check for OpenDocument (`docs/diacraft-format.md` 4.5), each with its source on its constant. Every key is folded
/// exactly: ODF names are compared as written. No attribute holds a prefix that a writer of ours changes, so the list of qualified values is empty.
pub const CANON_RULES: Rules = Rules {
    keyed: &[
        Keyed { child: name(MANIFEST, "file-entry"), key: FULL_PATH, fold: KeyFold::Exact },
        Keyed { child: name(STYLE, "style"), key: STYLE_KEY, fold: KeyFold::Exact },
        Keyed { child: name(STYLE, "font-face"), key: STYLE_NAME, fold: KeyFold::Exact },
        Keyed { child: name(DRAW, "marker"), key: DRAW_NAME, fold: KeyFold::Exact },
        Keyed { child: name(DRAW, "gradient"), key: DRAW_NAME, fold: KeyFold::Exact },
        Keyed { child: name(DRAW, "opacity"), key: DRAW_NAME, fold: KeyFold::Exact },
        Keyed { child: name(DRAW, "hatch"), key: DRAW_NAME, fold: KeyFold::Exact },
        Keyed { child: name(DRAW, "stroke-dash"), key: DRAW_NAME, fold: KeyFold::Exact },
        Keyed { child: name(DRAW, "fill-image"), key: DRAW_NAME, fold: KeyFold::Exact },
    ],
    lengths: LENGTH_ATTRIBUTES,
    numbers: NUMBER_ATTRIBUTES,
    paragraphs: PARAGRAPH_ELEMENTS,
    exact_text: EXACT_INLINE,
    absent_when_empty: EMPTY_CONTAINERS,
    absent_when_empty_under: EMPTY_UNDER,
    unordered: META_UNORDERED,
    parts_absent_when_empty: EMPTY_PARTS,
    ignored_attributes: IGNORED_ATTRIBUTES,
    ignored_children: IGNORED_CHILDREN,
    ignored_when_extra: EXTRA_MARKUP,
    twinned: TWINNED,
    free_names: FREE_NAMES,
    identified_by: IDENTIFIED_BY,
    doctype_parts: &[crate::package::MANIFEST_PATH],
    ..Rules::NONE
};

/// What a package's joined root names an attribute of a part's root, and a name both parts hold, in a name no flat file has (`package_document`): each is followed by
/// a number. Both start with [`MARKER_START`].
const ROOT_ATTRIBUTE_MARKER: &str = "part-root-attribute-";
const NAME_CLASH_MARKER: &str = "part-name-clash-";
/// What the markers start with: a flat file's own root attribute in no namespace that starts so is renamed ([`starts_like_a_marker`]).
const MARKER_START: &str = "part-";
/// What is put before the name of a flat file's own root attribute that starts like a marker, or like what such a name is given, so that no flat file can spell a marker
/// and two names of a flat file never become one.
const OWN_ATTRIBUTE_PREFIX: &str = "flat-";

/// The label a refusal that no part is named for is given (a pass of the check's own that is past a limit).
const COMPARED: &str = "the parts compared";
/// The name the one part of a flat comparison is shown under.
const DOCUMENT: &str = "office:document";

// ------------------------------------------------------------------------------------------------------------ two packages

/// The names the format's own list says are XML whatever the manifest says: the four parts and the manifest.
const XML_PARTS: [&str; 5] = ["content.xml", "styles.xml", "meta.xml", "settings.xml", "META-INF/manifest.xml"];

// ------------------------------------------------------------------------------------------------------- the flat document

/// The children of `office:document`, in the order of the standard, then the rank of everything else.
const R30: [&str; 8] = ["meta", "settings", "scripts", "font-face-decls", "styles", "automatic-styles", "master-styles", "body"];
const FONTS: usize = 3;
const AUTOMATIC: usize = 5;
/// The rank of a child that is no child of R30: kept, in the order it stands, after the eight.
const REST: usize = 8;

/// What one copied declaration costs besides its text: the attribute's own place in the tree.
const COPY_COST: usize = 64;

/// What joining the pieces of one container made: the children of the joined container, and whether a later part holds a name that an earlier one holds.
struct Joined {
    nodes: Vec<Node>,
    clash: bool,
}

const fn name(ns: &'static str, local: &'static str) -> Name {
    Name { ns, local }
}

const fn style_of(family: &'static str) -> Takes {
    Takes { element: name(STYLE, "style"), family }
}

const fn asks(attr: Name, on: Option<Name>, takes: &'static [Takes]) -> Reference {
    Reference { attr, on, takes, list: false }
}

const fn asks_for_a_list(attr: Name, on: Option<Name>, takes: &'static [Takes]) -> Reference {
    Reference { attr, on, takes, list: true }
}

/// Whether a package entry is `settings.xml`.
fn is_settings_part(entry: &str) -> bool {
    entry == "settings.xml"
}

/// Whether a package entry is `meta.xml`.
fn is_meta_part(entry: &str) -> bool {
    entry == "meta.xml"
}

/// Whether the name of an attribute of a flat file's root is one that is given [`OWN_ATTRIBUTE_PREFIX`]: in no namespace (no prefix: a prefix is
/// bound to a namespace, whatever it is called) and starting [`MARKER_START`], or [`OWN_ATTRIBUTE_PREFIX`] itself. The second is what makes the
/// renaming one-to-one: the names that are renamed are exactly those that start `part-` or `flat-`, and what they become starts `flat-`, so no
/// renamed name is another attribute's own. A renamed name is five bytes longer, so one within five bytes of the XML limit on an attribute is refused
/// as one past it (`xml_too_complex`).
fn starts_like_a_marker(key: &str) -> bool {
    !key.contains(':') && (key.starts_with(MARKER_START) || key.starts_with(OWN_ATTRIBUTE_PREFIX))
}

/// Whether the drawings in `a` and `b` have the same content, or what differs: each is a package or a flat `.fodg` (by its first bytes), read within
/// `limits` (so one that cannot be read is an error, with its class), then compared by [`CANON_RULES`]. `shown` of the answer lists the first 200
/// differences, with the part and a path of element names and positions, and no name a person chose. When either side is flat, both are compared as
/// the one flat document they read as (`docs/diacraft-format.md` 4.6). Besides what 4.8 says the check does not see, `xml:space` is not read, and an
/// element that holds only white space differs from one whose only children are empty containers between white space: a false difference, never a
/// false same.
pub fn compare_content(a: &[u8], b: &[u8], limits: &Limits) -> Result<ContentDiff, OdgError> {
    compare_content_counted(a, b, limits, &mut Work::default())
}

/// [`compare_content`], adding what the comparison cost to `work`: `canon_steps` and `canon_bytes`, and `xml_events` for the XML read, for the tests
/// that hold a cost to a count.
///
/// The container's cost is linear in the XML and `O(n log n)` in the siblings of one key set. Free names add one pass over each side's container of
/// automatic styles, with a budget charged before anything is built (the container's weight, 64 MiB): 1.5 to 2.1 times the steps and 1.8 to 2.8 times
/// the bytes, measured on 100,000 styles by `integration-tests/crates/odg/it/compare/canon_free_names_scale.rs`. The flat path builds one tree for
/// each side (parsed, joined, written and parsed again: four times the side's XML, which the part and XML limits bound before anything is built), and
/// makes a few passes over it. Measured by `canon_scale.rs` and `canon_hostile.rs` there: 7 steps for each declaration and each child of a root of
/// 20,000 of each, 6.6 steps for each attribute of two joined containers of 20,000, and 32 steps for each element of a flat file of 16,384 styles
/// against its package (1.4 times a package against a package).
pub fn compare_content_counted(a: &[u8], b: &[u8], limits: &Limits, work: &mut Work) -> Result<ContentDiff, OdgError> {
    match (Form::of(a), Form::of(b)) {
        (Form::Package, Form::Package) => compare_packages(a, b, limits, work),
        (form_a, form_b) => compare_flat(a, form_a, b, form_b, limits, work),
    }
}

fn limit_error(error: XmlError) -> OdgError {
    OdgError::Xml { part: COMPARED.to_owned(), error }
}

/// What the container refused, as this crate says it: a part past an XML limit or the budget of items, with its name, or the parts of both sides past the
/// budget of bytes (the limit on the XML bytes of a read, the same class).
fn canon_error(error: CanonError) -> OdgError {
    match error {
        CanonError::Xml { part, error } => OdgError::Xml { part, error },
        CanonError::TooLarge { limit, .. } => OdgError::Limit { kind: LimitKind::XmlBytes, max: limit },
        // The values of a part that name prefixes, read through the namespaces in scope, are longer than the limit: the XML error of its kind, naming the part.
        CanonError::Values { part, limit } => {
            OdgError::Xml { part, error: XmlError::AttributeTooLarge { limit: usize::try_from(limit).unwrap_or(usize::MAX) } }
        }
    }
}

/// The limits a package is read with: each package may inflate to half of what a comparison holds ([`MAX_COMPARE_BYTES`]), which the archive refuses from the
/// sizes it states, before anything is inflated.
fn halved(limits: &Limits) -> Limits {
    let mut limits = limits.clone();
    limits.container.max_package_bytes = limits.container.max_package_bytes.min(MAX_COMPARE_BYTES / 2);
    limits
}

/// The items one tree of the flat path may hold: the container's cap on one part's items, the reader's, and the comparison's budget, which the joined
/// document would be refused at in any case.
fn most_items(limits: &Limits) -> usize {
    limits.container.xml.max_nodes.min(limits.max_read_xml_nodes).min(MAX_COMPARE_ITEMS)
}

/// Whether a media type is XML's: it ends in `xml` (which covers `+xml`), parameters left off, and is not a picture's (`image/svg+xml` is a
/// picture, and a picture is the same bytes).
fn media_is_xml(media_type: &str) -> bool {
    let kind = media_type.split(';').next().unwrap_or_default().trim().to_ascii_lowercase();
    kind.ends_with("xml") && !kind.starts_with("image/")
}

/// Whether the file `name` of `package` is meant as XML: the format's own list (the four parts, the manifest and the signatures of `META-INF/`),
/// or its manifest row's media type.
fn is_xml(package: &Package, name: &str) -> bool {
    XML_PARTS.contains(&name)
        || (name.starts_with("META-INF/") && name.ends_with(".xml"))
        || package.manifest().entry(name).and_then(|row| row.media_type.as_deref()).is_some_and(media_is_xml)
}

/// The entries of a package as the check sees them: every file by its exact name with its bytes as inflated, and every folder as an entry with none.
fn entries_of(package: &Package) -> Vec<Entry<'_>> {
    package
        .entries()
        .map(|e| {
            let name = e.name.as_str();
            if e.folder {
                Entry { name, xml: false, bytes: &[] }
            } else {
                Entry { name, xml: is_xml(package, name), bytes: package.part(name).unwrap_or_default() }
            }
        })
        .collect()
}

fn compare_packages(a: &[u8], b: &[u8], limits: &Limits, work: &mut Work) -> Result<ContentDiff, OdgError> {
    // Every file is inflated: a comparison compares every part's bytes, and the trees are not kept (the check parses each part it compares). Each package
    // may inflate to half of what a comparison holds.
    let limits = &halved(limits);
    let pa = read_package(a, limits, work, false, Inflate::All)?;
    let pb = read_package(b, limits, work, false, Inflate::All)?;
    let (ea, eb) = (entries_of(&pa), entries_of(&pb));
    // An empty `settings.xml` or `meta.xml` is no part, and the manifest's row for it names nothing, on either side.
    let (gone_a, manifest_a) = empty_parts(&ea, limits, work);
    let (gone_b, manifest_b) = empty_parts(&eb, limits, work);
    let ea = without(ea, &gone_a, manifest_a.as_deref());
    let eb = without(eb, &gone_b, manifest_b.as_deref());
    // The entries of DiaCraft's own that only the written file (the second) has are no difference; those the source (the first) has are compared as written.
    let eb = without_extra_carrier(&ea, eb);
    // A row that says only what an entry the other side lacks, or the folder of the files under it, already says names nothing, on either side.
    let (rows_a, rows_b) = derived_rows(&ea, &eb, limits, work);
    let ea = without(ea, &[], rows_a.as_deref());
    let eb = without(eb, &[], rows_b.as_deref());
    for side in [&ea, &eb] {
        let xml_bytes = side.iter().filter(|e| e.xml).fold(0u64, |sum, e| sum.saturating_add(e.bytes.len() as u64));
        if xml_bytes > limits.max_xml_bytes {
            return Err(OdgError::Limit { kind: LimitKind::XmlBytes, max: limits.max_xml_bytes });
        }
    }
    compare_entries(&ea, &eb, false, &CANON_RULES, &limits.container.xml, work).map_err(canon_error)
}

/// A package's manifest as a tree: **an old writer's DOCTYPE is read, and is no content** (the container's [`ParseOptions::allow_external_doctype`], which every
/// other reading of a manifest here asks for): a manifest that has one is read as one that has none, and a manifest that does not parse is compared as it is.
fn parse_manifest(bytes: &[u8], limits: &Limits, work: &mut Work) -> Result<El, XmlError> {
    xml::parse_with_options(bytes, &limits.container.xml, ParseOptions { allow_external_doctype: true, ..ParseOptions::default() }, work)
}

/// The parts of one side that count as absent ([`EMPTY_PARTS`]: an empty `settings.xml` or `meta.xml`), and the side's manifest written again without the rows
/// that name them (`None` when there is none to leave out, or the manifest does not parse: it is then compared as it is, and the row is a difference, never a false same).
fn empty_parts<'p>(entries: &[Entry<'p>], limits: &Limits, work: &mut Work) -> (Vec<&'p str>, Option<Vec<u8>>) {
    let gone: Vec<&'p str> = entries.iter().filter(|e| part_holds_nothing(e, &CANON_RULES, &limits.container.xml, work)).map(|e| e.name).collect();
    if gone.is_empty() {
        return (gone, None);
    }
    let Some(manifest) = entries.iter().find(|e| e.name == crate::package::MANIFEST_PATH) else { return (gone, None) };
    let Ok(mut root) = parse_manifest(manifest.bytes, limits, work) else { return (gone, None) };
    let mut scopes = Scopes::default();
    scopes.enter_all(&root);
    let rows = root.children.len();
    root.children.retain(|node| {
        let Node::El(row) = node else { return true };
        if scopes.element(&row.name) != (MANIFEST, "file-entry") {
            return true;
        }
        let path = row.attrs.iter().find(|(k, _)| scopes.attribute(k) == (MANIFEST, "full-path")).map(|(_, v)| v.as_str());
        !path.is_some_and(|p| gone.contains(&p))
    });
    add(&mut work.canon_steps, rows);
    let mut out = Vec::new();
    match write_element(&mut out, &root) {
        Ok(()) => (gone, Some(out)),
        Err(_) => (gone, None),
    }
}

/// The manifest rows of each side that count as nothing, and each side's manifest written again without them (`None` for a side with none to leave out, or a manifest that
/// does not parse: it is then compared as it is, and every row is a difference, never a false same). A row is left out of a side's manifest when **the other side's manifest has no row
/// of its path** and either:
/// - it names an **entry that only this side holds**, a file or a folder: the row says what the entry says, and the entry is the difference (the thumbnail the writer wrote, the file of
///   DiaCraft's own data); or
/// - it names a **folder that files of this side stand under** and is **a plain one**: it states no media type (the row of a folder says none), or it is the row of DiaCraft's own folder
///   with the media type the writer gives it (`DiaCraft/`: it has none of its own to say). A folder row with a media type that names a kind (an embedded object's folder), a folder no
///   file stands under, a row for a path that is no entry, and a row for an entry both sides hold stay: each says more than the files do.
///
/// A row both manifests have, however it differs, is compared as every row is.
fn derived_rows(a: &[Entry<'_>], b: &[Entry<'_>], limits: &Limits, work: &mut Work) -> (Option<Vec<u8>>, Option<Vec<u8>>) {
    let (Some(ma), Some(mb)) =
        (a.iter().find(|e| e.name == crate::package::MANIFEST_PATH), b.iter().find(|e| e.name == crate::package::MANIFEST_PATH))
    else {
        return (None, None);
    };
    let (Ok(mut ra), Ok(mut rb)) = (parse_manifest(ma.bytes, limits, work), parse_manifest(mb.bytes, limits, work)) else {
        return (None, None);
    };
    let (side_a, side_b) = (Side::of(&ra, a), Side::of(&rb, b));
    add(&mut work.canon_steps, side_a.rows.len().saturating_add(side_b.rows.len()).saturating_add(a.len()).saturating_add(b.len()));
    // The rows of DiaCraft's own entries and folder that only the written file (the second) lists are no difference either.
    let mut gone_b = side_b.derived(&side_a);
    gone_b.extend(side_b.rows.keys().filter(|path| is_carrier(path) && !side_a.rows.contains_key(path.as_str())).cloned());
    let gone_a = side_a.derived(&side_b);
    (rewritten(&mut ra, &gone_a, work), rewritten(&mut rb, &gone_b, work))
}

/// The manifest `root` written again without the rows of the paths `gone`, or `None` when there are none to leave out or it cannot be written.
fn rewritten(root: &mut El, gone: &HashSet<String>, work: &mut Work) -> Option<Vec<u8>> {
    if gone.is_empty() {
        return None;
    }
    let mut scopes = Scopes::default();
    scopes.enter_all(root);
    let rows = root.children.len();
    root.children.retain(|node| {
        let Node::El(row) = node else { return true };
        if scopes.element(&row.name) != (MANIFEST, "file-entry") {
            return true;
        }
        let path = row.attrs.iter().find(|(k, _)| scopes.attribute(k) == (MANIFEST, "full-path")).map(|(_, v)| v.as_str());
        !path.is_some_and(|p| gone.contains(p))
    });
    add(&mut work.canon_steps, rows);
    let mut out = Vec::new();
    write_element(&mut out, root).ok().map(|()| out)
}

/// Whether an entry or a row is DiaCraft's own: under the folder `DiaCraft/` (the folder itself included), compared ASCII case-insensitively as the reader compares it.
fn is_carrier(path: &str) -> bool {
    path.get(..crate::ext::items::FOLDER.len()).is_some_and(|head| head.eq_ignore_ascii_case(crate::ext::items::FOLDER))
}

/// The entries `second` without those of DiaCraft's own (under `DiaCraft/`) that `first` has no entry of the name of (what a writer adds of its own counts as nothing, and
/// what the source held is compared as written, so that an entry the source had and the written file lacks is a missing part).
fn without_extra_carrier<'p>(first: &[Entry<'p>], second: Vec<Entry<'p>>) -> Vec<Entry<'p>> {
    let held: HashSet<&str> = first.iter().filter(|e| is_carrier(e.name)).map(|e| e.name).collect();
    second.into_iter().filter(|e| !is_carrier(e.name) || held.contains(e.name)).collect()
}

/// `entries` without the parts `gone`, its manifest's bytes `manifest` when there are such (see [`empty_parts`]).
fn without<'p>(entries: Vec<Entry<'p>>, gone: &[&str], manifest: Option<&'p [u8]>) -> Vec<Entry<'p>> {
    entries
        .into_iter()
        .filter(|e| !gone.contains(&e.name))
        .map(|e| match manifest {
            Some(bytes) if e.name == crate::package::MANIFEST_PATH => Entry { bytes, ..e },
            _ => e,
        })
        .collect()
}

/// The part of a package each of the children comes from: the parts that may hold it, by their name.
fn rank_in_part(part: &str, local: &str) -> Option<usize> {
    let rank = R30.iter().position(|n| *n == local)?;
    let holds = matches!(
        (part, rank),
        ("meta.xml", 0) | ("settings.xml", 1) | ("content.xml", 2 | 7) | ("styles.xml", 4 | 6) | ("content.xml" | "styles.xml", FONTS | AUTOMATIC)
    );
    holds.then_some(rank)
}

fn is_declaration(key: &str) -> bool {
    key == "xmlns" || key.starts_with("xmlns:")
}

fn add(counter: &mut u64, n: usize) {
    *counter = counter.saturating_add(n as u64);
}

/// The rank of the root child `el`: the order of R30, when it is an office child of that name, else [`REST`].
fn rank_of(el: &El, scopes: &mut Scopes) -> usize {
    let pushed = scopes.enter(el);
    let (ns, local) = scopes.element(&el.name);
    let rank = if ns == OFFICE { R30.iter().position(|n| *n == local).unwrap_or(REST) } else { REST };
    scopes.leave(pushed);
    rank
}

/// The nodes that fall in each rank, in order (nine lists, the last [`REST`]).
fn buckets() -> Vec<Vec<Node>> {
    (0..=REST).map(|_| Vec::new()).collect()
}

fn put(buckets: &mut [Vec<Node>], rank: usize, node: Node) {
    if let Some(bucket) = buckets.get_mut(rank) {
        bucket.push(node);
    }
}

/// The entry an `href` names, with its bytes: percent-decoded with a leading `./` dropped, else as written (as the reader).
fn entry_named<'p>(package: &'p Package, href: &str) -> Option<(String, &'p [u8])> {
    let decoded = percent_decode(href);
    let stripped = decoded.strip_prefix("./").unwrap_or(&decoded);
    if let Some(bytes) = package.part(stripped) {
        return Some((stripped.to_owned(), bytes));
    }
    let plain = href.strip_prefix("./").unwrap_or(href);
    package.part(plain).map(|bytes| (plain.to_owned(), bytes))
}

/// The media type of a picture the way `write/splice/package/convert.rs` writes it into a flat file: the manifest's row for the entry when it has a
/// type, else the type the bytes' own signature says (never the name's), else `application/octet-stream`.
fn media_of<'p>(package: &'p Package, name: &str, bytes: &[u8]) -> &'p str {
    let row = package.manifest().entry(name).and_then(|row| row.media_type.as_deref()).filter(|media| !media.is_empty());
    row.unwrap_or_else(|| crate::package::picturetype::picture_kind(bytes).map_or("application/octet-stream", |kind| kind.media))
}

/// `office:binary-data` as the picture's bytes: base64 read with white space skipped and written without line breaks. Text that is not base64 is left as
/// written (and then differs from any other text). What is charged is what the data decodes to: the white space in it is the file's own and costs nothing.
fn canonical_data(el: &mut El, pictures: &mut Pictures<'_, '_>, work: &mut Work) -> Result<(), OdgError> {
    let mut text = String::new();
    let mut read = 0usize;
    for node in &el.children {
        match node {
            Node::Text(t) | Node::CData(t) => {
                read = read.saturating_add(t.len());
                text.extend(t.chars().filter(|c| !c.is_ascii_whitespace()));
            }
            Node::Comment(_) => {}
            // Anything else in it is not a picture's data: left as it is.
            _ => return Ok(()),
        }
    }
    add(&mut work.canon_bytes, read);
    pictures.charge(text.len() / 4 * 3 + 3)?;
    let Some(bytes) = crate::ext::body::base64_decoded(&text) else { return Ok(()) };
    el.children = if bytes.is_empty() { Vec::new() } else { vec![Node::Text(crate::ext::body::base64_text(&bytes))] };
    Ok(())
}

/// A `draw:image` or `draw:fill-image` is its picture's bytes.
/// * In **a flat file** an `xlink:href` beside inline data is ignored: it is dropped.
/// * In **a package** the reader follows the href whatever the element holds (`read/elements/shapes.rs`), so the href wins. One that names an entry of the package is replaced by
///   that entry as inline data, charged by the base64 it makes, and the data beside it (which the reader never looks at) is removed; and a `draw:image` that states no
///   `draw:mime-type` is given the one `convert.rs` writes for it ([`media_of`]), so that a flat file written by a producer of ours is the same (the
///   media type is content). One that names no entry (an address, a missing file) is kept as an attribute, with the data beside it, so that it differs from any flat
///   file's picture.
///
/// Gives the place of the data it made, which the walk does not go into again.
fn picture_element(
    el: &mut El,
    fill: bool,
    scopes: &mut Scopes,
    pictures: &mut Pictures<'_, '_>,
    work: &mut Work,
) -> Result<Option<usize>, OdgError> {
    let mut data_at: Vec<usize> = Vec::new();
    for (i, node) in el.children.iter().enumerate() {
        if let Node::El(child) = node {
            let pushed = scopes.enter(child);
            let (ns, local) = scopes.element(&child.name);
            if ns == OFFICE && local == "binary-data" {
                data_at.push(i);
            }
            scopes.leave(pushed);
        }
    }
    let at = el.attrs.iter().position(|(key, _)| !is_declaration(key) && scopes.attribute(key) == (XLINK, "href"));
    let Some(at) = at else { return Ok(None) };
    let Some(package) = pictures.package else {
        if !data_at.is_empty() {
            el.attrs.remove(at);
        }
        return Ok(None);
    };
    let Some((name, bytes)) = el.attrs.get(at).and_then(|(_, href)| entry_named(package, href)) else { return Ok(None) };
    pictures.charge(bytes.len().div_ceil(3).saturating_mul(4))?;
    add(&mut work.canon_bytes, bytes.len());
    let states_media = el.attrs.iter().any(|(key, _)| !is_declaration(key) && key.split_once(':').is_some_and(|(_, local)| local == "mime-type"));
    let media = (!fill && !states_media).then(|| media_of(package, &name, bytes));
    // The element's own prefix says the attribute's namespace (it is the drawing's); an element in the default namespace declares one for the purpose.
    let own_prefix = el.name.split_once(':').map(|(prefix, _)| prefix.to_owned());
    if let Some(media) = media {
        let key = own_prefix.as_ref().map_or_else(|| "canon-draw:mime-type".to_owned(), |prefix| format!("{prefix}:mime-type"));
        let declares = if own_prefix.is_none() { "xmlns:canon-draw".len() + DRAW.len() } else { 0 };
        pictures.charge(key.len().saturating_add(media.len()).saturating_add(declares).saturating_add(COPY_COST))?;
        if own_prefix.is_none() {
            el.attrs.push(("xmlns:canon-draw".to_owned(), DRAW.to_owned()));
        }
        el.attrs.push((key, media.to_owned()));
    }
    let data = El {
        name: "office:binary-data".to_owned(),
        attrs: vec![("xmlns:office".to_owned(), OFFICE.to_owned())],
        children: if bytes.is_empty() { Vec::new() } else { vec![Node::Text(crate::ext::body::base64_text(bytes))] },
    };
    // The attribute was found before the ones above were added, and nothing before it moves.
    el.attrs.remove(at);
    let mut index = 0usize;
    el.children.retain(|_| {
        let keep = data_at.binary_search(&index).is_err();
        index += 1;
        keep
    });
    el.children.insert(0, Node::El(data));
    Ok(Some(0))
}

/// The walk that puts every picture in its canonical form, one pass, recursing no deeper than the parser's ceiling.
fn pictures_of(el: &mut El, depth: usize, scopes: &mut Scopes, pictures: &mut Pictures<'_, '_>, work: &mut Work) -> Result<(), OdgError> {
    if depth > XML_DEPTH_CEILING {
        return Err(limit_error(XmlError::TooDeep { limit: XML_DEPTH_CEILING }));
    }
    add(&mut work.canon_steps, 1 + el.attrs.len());
    let pushed = scopes.enter(el);
    let result = pictures_below(el, depth, scopes, pictures, work);
    scopes.leave(pushed);
    result
}

fn pictures_below(el: &mut El, depth: usize, scopes: &mut Scopes, pictures: &mut Pictures<'_, '_>, work: &mut Work) -> Result<(), OdgError> {
    let (ns, local) = scopes.element(&el.name);
    let (is_data, is_image, fill) =
        (ns == OFFICE && local == "binary-data", ns == DRAW && (local == "image" || local == "fill-image"), local == "fill-image");
    if is_data {
        return canonical_data(el, pictures, work);
    }
    // An image first: what it holds that its href replaces is gone before the walk goes into it.
    let made = if is_image { picture_element(el, fill, scopes, pictures, work)? } else { None };
    for (i, node) in el.children.iter_mut().enumerate() {
        if made == Some(i) {
            continue;
        }
        if let Node::El(child) = node {
            pictures_of(child, depth + 1, scopes, pictures, work)?;
        }
    }
    Ok(())
}

/// The root of a flat file, its children in the order.
fn flat_document(bytes: &[u8], limits: &Limits, work: &mut Work) -> Result<El, OdgError> {
    // The reader's own caps for one part of one XML document, before anything is parsed.
    let cap = limits.container.max_part_bytes;
    if bytes.len() as u64 > cap {
        return Err(OdgError::Container(ContainerError::PartTooLarge { name: DOCUMENT.to_owned(), limit: cap }));
    }
    if bytes.len() as u64 > limits.max_xml_bytes {
        return Err(OdgError::Limit { kind: LimitKind::XmlBytes, max: limits.max_xml_bytes });
    }
    let mut xml_limits = limits.container.xml.clone();
    xml_limits.max_nodes = most_items(limits);
    let mut root = xml::parse_counted(bytes, &xml_limits, work).map_err(|error| OdgError::Xml { part: DOCUMENT.to_owned(), error })?;
    let mut scopes = Scopes::default();
    scopes.enter(&root);
    if scopes.element(&root.name) != (OFFICE, "document") {
        return Err(OdgError::UnexpectedFlatRoot { root: crate::report::shown_plain(&root.name) });
    }
    // A flat file has no place for the markers of a package's joined root: its own root attribute that starts like one is renamed, so that it can never be one.
    for (key, _) in &mut root.attrs {
        if starts_like_a_marker(key) {
            key.insert_str(0, OWN_ATTRIBUTE_PREFIX);
        }
    }
    let mut ranked = buckets();
    let mut taken = [false; REST];
    for mut node in std::mem::take(&mut root.children) {
        let rank = match &node {
            Node::El(child) => rank_of(child, &mut scopes),
            _ => REST,
        };
        // The first of each of the children is that child; a repeat is kept after them, never merged, as a package's is. (`taken` has a place for each
        // of the eight and none for the rest.)
        let rank = match taken.get_mut(rank) {
            Some(seen) if !*seen => {
                *seen = true;
                rank
            }
            _ => REST,
        };
        // The one container of faces holds each face once, as the package side's joined one does.
        if rank == FONTS
            && let Node::El(container) = &mut node
        {
            drop_repeated_faces(container);
        }
        put(&mut ranked, rank, node);
    }
    add(&mut work.canon_steps, ranked.iter().map(Vec::len).sum());
    root.children = ranked.into_iter().flatten().collect();
    Ok(root)
}

/// The prefixes the names in `el`'s tree use (`""` for an element with no prefix), which is what decides what its declarations mean to it, and how many
/// elements and attributes were looked at (for the cost count). One pass over the tree, on an explicit stack.
fn prefixes_used(el: &El) -> (HashSet<&str>, usize) {
    let mut used = HashSet::new();
    let mut looked = 0usize;
    let mut stack = vec![el];
    while let Some(el) = stack.pop() {
        looked = looked.saturating_add(1).saturating_add(el.attrs.len());
        used.insert(match el.name.split_once(':') {
            Some((prefix, _)) => prefix,
            None => "",
        });
        for (key, _) in el.attrs.iter().filter(|(k, _)| !is_declaration(k)) {
            if let Some((prefix, _)) = key.split_once(':') {
                used.insert(prefix);
            }
        }
        for node in &el.children {
            if let Node::El(child) = node {
                stack.push(child);
            }
        }
    }
    (used, looked)
}

/// The prefix a declaration key binds (`""` for `xmlns`), or none for a key that is no declaration.
fn declared_prefix(key: &str) -> Option<&str> {
    if key == "xmlns" { Some("") } else { key.strip_prefix("xmlns:") }
}

/// The declarations in `attrs`, by the prefix each binds (the last of a prefix bound twice cannot be: a parsed tree has none).
fn declarations(attrs: &[(String, String)]) -> HashMap<&str, (&str, &str)> {
    attrs.iter().filter_map(|(k, v)| declared_prefix(k).map(|p| (p, (k.as_str(), v.as_str())))).collect()
}

/// Puts on `child` the declarations in `decls` for the prefixes its tree uses and that it does not bind itself: what a child that leaves the root of its part
/// needs to mean what it meant there. Each copy is charged (its key, its address and a fixed cost for the attribute) before it is made, and the passes are
/// counted, so the cost is the names in the tree and no more: never the child's count times the root's.
fn carry(child: &mut El, decls: &HashMap<&str, (&str, &str)>, added: &mut Added, work: &mut Work) -> Result<(), OdgError> {
    if decls.is_empty() {
        return Ok(());
    }
    let mut copies: Vec<(&str, &str)> = Vec::new();
    {
        let (used, looked) = prefixes_used(child);
        add(&mut work.canon_steps, looked.saturating_add(used.len()));
        let own: HashSet<&str> = child.attrs.iter().filter_map(|(k, _)| declared_prefix(k)).collect();
        for prefix in used {
            if let Some(&(key, value)) = decls.get(prefix).filter(|_| !own.contains(prefix)) {
                added.charge(key.len().saturating_add(value.len()).saturating_add(COPY_COST))?;
                add(&mut work.canon_bytes, key.len().saturating_add(value.len()));
                copies.push((key, value));
            }
        }
    }
    for (key, value) in copies {
        child.attrs.push((key.to_owned(), value.to_owned()));
    }
    Ok(())
}

/// How many items a parsed tree holds, as the parser counts them against its limit: each element, attribute and child that is not an element.
fn items_of(root: &El) -> usize {
    let mut items = 0usize;
    let mut stack = vec![root];
    while let Some(el) = stack.pop() {
        items = items.saturating_add(1).saturating_add(el.attrs.len());
        for node in &el.children {
            match node {
                Node::El(child) => stack.push(child),
                _ => items = items.saturating_add(1),
            }
        }
    }
    items
}

/// A flat file's one container of faces holds each face once: a face written twice exactly is one.
fn drop_repeated_faces(container: &mut El) {
    let mut faces = Faces::default();
    container.children.retain(|node| match node {
        Node::El(child) => !faces.repeats(child),
        _ => true,
    });
}

/// What names a child of a container of styles or faces, as a number made of its element, its `style:family` (none for a face or a page layout) and its
/// `style:name`; `None` for a child with no name. The scopes are those of the container. Two children of one number are of one name, or (once in 2^64) look so: the
/// check reports a difference for such a pair, which is the safe side.
fn name_key(child: &El, scopes: &mut Scopes) -> Option<u64> {
    let pushed = scopes.enter(child);
    let (ns, local) = scopes.element(&child.name);
    let (mut name, mut family) = (None, "");
    for (key, value) in child.attrs.iter().filter(|(k, _)| !is_declaration(k)) {
        match scopes.attribute(key) {
            (STYLE, "name") => name = Some(value.as_str()),
            (STYLE, "family") => family = value.as_str(),
            _ => {}
        }
    }
    let key = name.map(|name| {
        let mut hasher = DefaultHasher::new();
        (ns, local, family, name).hash(&mut hasher);
        hasher.finish()
    });
    scopes.leave(pushed);
    key
}

/// The children two parts hold under one name, joined into the one a flat file has: the first one's element, then the others' children in turn. A later one
/// keeps what its part's root bound: when it binds nothing the first does not bind the same, its declarations go on each of its children (so a prefix means
/// what it meant in its part), and when a plain attribute of it disagrees with the first's the two stay two elements, which is a difference from any flat file
/// and never a false same. With `faces`, a face that is written exactly as one before it, in the same context of declarations, is that one (a face declared in
/// both parts is one; so is a face written twice in one part).
///
/// **A name that both parts hold is a clash** (`clash` of the answer): a child of a later part with the `style:name` (and `style:family`) of a child
/// of an earlier part, a face that is not that face, an automatic style of the same name in both. The package reader gives the content its own
/// part's, while a flat file's one container is read first-come, and `convert.rs` refuses to join them (`names_are_disjoint`); no flat file is the
/// same as such a package, and the caller says so.
fn join(pieces: Vec<Node>, faces: bool, added: &mut Added, work: &mut Work) -> Result<Joined, OdgError> {
    let mut out: Vec<El> = Vec::new();
    let mut clash = false;
    let mut seen = Faces::default();
    // The names the first piece holds. (Two pieces reach here at the most, one for each of the two parts that may hold the container, so the names of a later piece
    // are compared with the first's alone.)
    let mut names: HashSet<u64> = HashSet::new();
    for piece in pieces {
        let Node::El(mut piece) = piece else { continue };
        add(&mut work.canon_steps, 1usize.saturating_add(piece.attrs.len()).saturating_add(piece.children.len()));
        let mut scopes = Scopes::default();
        scopes.enter(&piece);
        let Some(first) = out.first_mut() else {
            // The first piece: its names are the ones a later piece may repeat, and a face written twice in it is one.
            let mut kept = Vec::with_capacity(piece.children.len());
            for node in std::mem::take(&mut piece.children) {
                if let Node::El(child) = &node {
                    if faces && seen.repeats(child) {
                        continue;
                    }
                    add(&mut work.canon_steps, 1usize.saturating_add(child.attrs.len()));
                    names.extend(name_key(child, &mut scopes));
                }
                kept.push(node);
            }
            piece.children = kept;
            out.push(piece);
            continue;
        };
        // The attributes of the later container that are no declarations: those the first has must agree (looked up in a map, so a container of many attributes
        // costs its count), and those it lacks are added to it.
        let new_plain: Vec<(String, String)> = {
            let held: HashMap<&str, &str> = first.attrs.iter().filter(|(k, _)| !is_declaration(k)).map(|(k, v)| (k.as_str(), v.as_str())).collect();
            let joinable = piece.attrs.iter().filter(|(k, _)| !is_declaration(k)).all(|(k, v)| held.get(k.as_str()).is_none_or(|have| have == v));
            if !joinable {
                out.push(piece);
                continue;
            }
            piece.attrs.iter().filter(|(k, _)| !is_declaration(k) && !held.contains_key(k.as_str())).cloned().collect()
        };
        first.attrs.extend(new_plain);
        let first_decls = declarations(&first.attrs);
        let later_decls = declarations(&piece.attrs);
        // The same context: every declaration the later part's root made the first's root made too.
        let same_context = later_decls.iter().all(|(prefix, (_, address))| first_decls.get(prefix).is_some_and(|(_, held)| held == address));
        for mut node in piece.children {
            if let Node::El(child) = &mut node {
                add(&mut work.canon_steps, 1usize.saturating_add(child.attrs.len()));
                let key = name_key(child, &mut scopes);
                // The same element in the same context of the prefixes it uses is the same face.
                let alike = same_context || {
                    let (used, looked) = prefixes_used(child);
                    add(&mut work.canon_steps, looked);
                    used.iter().all(|prefix| later_decls.get(prefix).map(|d| d.1) == first_decls.get(prefix).map(|d| d.1))
                };
                if faces && alike && seen.repeats(child) {
                    continue;
                }
                if let Some(key) = key {
                    clash |= names.contains(&key);
                }
                if !same_context {
                    carry(child, &later_decls, added, work)?;
                }
            }
            first.children.push(node);
        }
    }
    Ok(Joined { nodes: out.into_iter().map(Node::El).collect(), clash })
}

/// The one flat document a package reads as (`docs/diacraft-format.md` 4.6), each package read within half of what a comparison holds ([`halved`]):
/// its four XML parts parsed with one budget of items between them (`package::package_parts`), the two shared children joined with `styles.xml`'s
/// first ([`join`]), an attribute of a part's root or a name both parts hold put on the root under a marker ([`ROOT_ATTRIBUTE_MARKER`],
/// [`NAME_CLASH_MARKER`]), and each picture an `xlink:href` names put in as its bytes ([`picture_element`]).
fn package_document(bytes: &[u8], limits: &Limits, work: &mut Work) -> Result<El, OdgError> {
    let limits = &halved(limits);
    let package = read_package(bytes, limits, work, false, Inflate::All)?;
    let mut parts = package::package_parts(&package, limits, work)?;
    let (children, clashes) = package::join_parts(std::mem::take(&mut parts.ranked), &mut parts.added, work)?;
    let attrs = package::package_attrs(&package, &parts, &clashes);
    let mut root = El { name: DOCUMENT.to_owned(), attrs, children };
    let mut pictures = Pictures { package: Some(&package), added: &mut parts.added };
    pictures_of(&mut root, 0, &mut Scopes::default(), &mut pictures, work)?;
    Ok(root)
}

/// The one flat document a side is, as bytes: a flat file as it is with its children in order, a package as its parts say.
fn flat_space(bytes: &[u8], form: Form, limits: &Limits, work: &mut Work) -> Result<Vec<u8>, OdgError> {
    let root = match form {
        Form::Flat => {
            let mut root = flat_document(bytes, limits, work)?;
            let mut added = Added::of(limits);
            let mut pictures = Pictures { package: None, added: &mut added };
            pictures_of(&mut root, 0, &mut Scopes::default(), &mut pictures, work)?;
            root
        }
        Form::Package => package_document(bytes, limits, work)?,
    };
    let out = xml::to_bytes(&root, &[], &[], false)
        .map_err(|e| OdgError::Xml { part: DOCUMENT.to_owned(), error: XmlError::Malformed { offset: 0, message: e.to_string() } })?;
    add(&mut work.canon_bytes, out.len());
    Ok(out)
}

fn compare_flat(a: &[u8], form_a: Form, b: &[u8], form_b: Form, limits: &Limits, work: &mut Work) -> Result<ContentDiff, OdgError> {
    let da = flat_space(a, form_a, limits, work)?;
    let db = flat_space(b, form_b, limits, work)?;
    let ea = [Entry { name: DOCUMENT, xml: true, bytes: &da }];
    let eb = [Entry { name: DOCUMENT, xml: true, bytes: &db }];
    compare_entries(&ea, &eb, false, &CANON_RULES, &limits.container.xml, work).map_err(canon_error)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/compare/canon/tests.rs"]
mod tests;
