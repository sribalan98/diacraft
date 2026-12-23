//! What a format tells the check (the lists of section 4.3): each is a list of names, and an empty list turns the rule off.

use super::{Keyed, Name, Placed, QKind};

/// An attribute that says again what another attribute of its element says ([`Rules::twinned`]): `attr`, whose `with` is the twin.
#[derive(Debug, Clone, Copy)]
pub struct Twin {
    pub attr: Name,
    pub with: Name,
}

/// An attribute whose value names namespaces through prefixes, so that the prefix's namespace is part of what the value says.
#[derive(Debug, Clone, Copy)]
pub struct Qualified {
    pub attr: Name,
    /// The element the attribute is read on, or any element with the attribute (`Requires` is the attribute of one element only).
    pub on: Option<Name>,
    pub kind: QKind,
}

/// What a format tells the check (the lists of section 4.3): each is a list of names, and an empty list turns the rule off.
#[derive(Debug, Clone, Copy)]
pub struct Rules {
    /// Siblings whose order has no meaning.
    pub keyed: &'static [Keyed],
    /// Attributes the format types as a number or a length, which may be respelled (`1.50` for `1.5`). Only an attribute a writer is shown
    /// to respell goes here: one that holds text must not, or `007` and `7` pass as the same.
    pub numbers: &'static [Name],
    /// Attributes the format types as an OpenDocument length or percentage, which may be respelled the way ODF's own reading does
    /// (`same_length`: no `+`, no exponent, a unit of the length's list). An attribute in both this list and `numbers` is read as a length.
    pub lengths: &'static [Name],
    /// Attributes whose value holds prefixes (see [`Qualified`]): they are compared by the namespaces the prefixes name, so that a prefix
    /// that is declared again as another namespace, or no longer declared, is a difference, and a prefix renamed is not. Namespace
    /// declarations are otherwise ignored, so without this a declaration only a value uses could change unseen.
    pub qnames: &'static [Qualified],
    /// Elements of paragraph content, whose white space follows ODF's rules.
    pub paragraphs: &'static [Name],
    /// Elements that mix text with other children and whose white space is content, so that blank text in them is never ignored: without
    /// this a shape's text of one space beside a marker would be the same as no text. A format with no such element lists none.
    pub exact_text: &'static [Name],
    /// Elements that are the same as none when they hold nothing (an *empty container*): no attribute (a namespace declaration is none), no child
    /// element, no processing instruction and no text but white space (comments are no content here, as everywhere), read on the tree as it was written: an
    /// element that holds an empty element of the list is not empty. Such a child is left out of its parent, so a part that writes one and a part that
    /// leaves it out are the same. **Only when every copy of the name among the siblings is empty**:
    /// a name written twice where one copy holds something is kept as written, since a reader that takes the first copy reads the file differently from one
    /// that has only the full one. An element that is also [`Rules::keyed`] is never left out, and neither is one in a paragraph. A format lists an element
    /// here only on a source that says an empty one holds exactly what an absent one holds, wherever it stands; a source that says so of a child of one
    /// parent is listed in [`Rules::absent_when_empty_under`]. The blank text around such a child is read while the child still stands, as spacing
    /// between children: `<a> <e/> </a>` is `<a/>`, and is not `<a> </a>` (blank text with no child beside it is content).
    pub absent_when_empty: &'static [Name],
    /// Children that are the same as none when they hold nothing **under one parent only** ([`EmptyUnder`]): read as [`Rules::absent_when_empty`] reads its
    /// list, for a child named in an entry's `children` whose parent is the entry's `parent`. The same name under any other element is the element it is,
    /// empty or not. A format lists a child here on a source that names the parent.
    pub absent_when_empty_under: &'static [EmptyUnder],
    /// Children of one parent whose order **among themselves** has no meaning ([`Unordered`]): under an element named `parent`, the children named in
    /// `children` are compared in the order of the list, each name's copies in the order written, and they take the places they had among the parent's
    /// items, so that every other child keeps its place. A format lists a set here only on a source that says its order is no content.
    pub unordered: &'static [Unordered],
    /// Parts that are the same as no part when they hold nothing ([`EmptyPart`]): a part on **one side only** whose name is of an entry's kind
    /// ([`EmptyPart::named`]), that is meant as XML, parses, has that entry's root and whose root holds nothing (as [`Rules::absent_when_empty`] reads it:
    /// no attribute, no child element, no instruction, no text but white space) is no difference. **A part of any other name is a part whatever its root
    /// holds**: a format keeps a part it does not know, so dropping one is a difference. A part of the kind that holds something, a part that does not parse,
    /// and one larger than [`MAX_EMPTY_PART_BYTES`](crate::canon::MAX_EMPTY_PART_BYTES) are compared as before (a missing or an extra part). A format lists a kind here only on a source that
    /// says such a part, empty, says what no part says.
    pub parts_absent_when_empty: &'static [EmptyPart],
    /// Attributes that **count as nothing wherever they stand**, as a namespace declaration counts as nothing: left out of what an element is compared by, and no
    /// content of an element that [`Rules::absent_when_empty`] or an [`EmptyPart`] asks to hold nothing. A format lists an attribute here only on a ruling that says
    /// its value is no fact about the document (ODF's `office:version`, a writer says the one version it writes). The name is read through the
    /// declarations in force where the attribute stands, its own element's among them.
    pub ignored_attributes: &'static [Name],
    /// Children that **count as nothing under one parent** ([`IgnoredUnder`]): under an element named `parent`, a child named in `children` is left out before anything else is
    /// read, and is no content of a parent that [`Rules::absent_when_empty`], [`Rules::absent_when_empty_under`] or an [`EmptyPart`] asks to hold nothing. A format lists a child
    /// here only on a ruling that says its text is no fact about the document (ODF's `meta:generator`, a writer says its own name). The same name under any other
    /// parent is the element it is.
    ///
    /// **Blank text beside such a child** (or beside one of a namespace of [`Rules::ignored_when_extra`]) is spacing, as it is beside an empty container: the child
    /// stands in the tree as written, so `<a> <g/></a>` holds no text and is not `<a> </a>`. That is a false difference and never a false same: reading the child as
    /// absent would make a source written with indents (`<m>` and a line break around its only child that counts as nothing) differ from the same document
    /// written without them, which is the commoner case, and only a rule that looks at both documents at once could have both.
    pub ignored_children: &'static [IgnoredUnder],
    /// Namespaces whose attributes and elements **count as nothing when they are only in the second document**, the one the first became: a program's own markup that it adds when it
    /// writes a document (ODF's `diacraft:` extension). **The comparison is oriented by it**: what the first document holds of such a namespace must be in the second (an
    /// attribute with its value, an element equal to one of it), and what only the second holds is no difference, so that the count of `compare(a, b)` is not that of `compare(b, a)` for
    /// a document that has such markup. A format that lists none is symmetric, as before. Such an attribute is left out of the hash that aligns children, so that a child that a program
    /// marked is still aligned with the child it was.
    pub ignored_when_extra: &'static [&'static str],
    /// Attributes that **count as nothing when only the second document has them, beside an equal twin** ([`Twin`]): an attribute that says again what another attribute of
    /// its element says, in the form a later version of the format takes (ODF's `xml:id` beside `draw:id`: a file of ODF 1.0 or 1.1 cannot say the first, and a writer that raises the
    /// version adds it). **The comparison is oriented by it**, as by [`Rules::ignored_when_extra`]: what the first document holds is compared as written, so an attribute of the first that the
    /// second lacks is a difference; and the attribute counts as nothing only while the element holds its twin with the same value. A format that lists none is symmetric, as before.
    pub twinned: &'static [Twin],
    /// Names that are free ([`FreeNames`]): the names of the definitions a document gives its own automatic things (ODF's automatic styles) and the references to
    /// them are compared by what the definition says, so that two documents that differ only in the names they chose are the same. At most one entry is read.
    pub free_names: &'static [FreeNames],
    /// Children that name their own place by an attribute and may say nothing in one ([`Placed`]): an absent attribute is read as the count of the children of
    /// the name before it, so that `<s><r/><r/></s>` is `<s><r i="0"/><r i="1"/></s>`. A format lists one only on a source that says an absent place means the count.
    pub placed: &'static [Placed],
    /// **What says which thing an element is**: the attributes whose values name an element among its siblings (a page's, a shape's or a style's name, an identifier). An
    /// element that has any of them is told from its siblings by its name and the values of those it has, in this list's order: **the second key of the alignment** of the children that are
    /// not keyed ([`MAX_ALIGNED`](crate::canon::MAX_ALIGNED), `align.rs`), so that a page or a shape that changed, put in, taken out or written in another place is still matched with the page or the shape it is. A format
    /// lists an attribute only on a source that says it names a thing among its siblings. It is never what makes two children the same: every pair is compared in full. An empty list tries
    /// no such key.
    pub identified_by: &'static [Name],
    /// **The parts that may begin with a DOCTYPE** that holds only a name and an external id and no internal subset, by their exact names as the entry gives them: the
    /// OpenDocument manifest, which an old OpenOffice.org writer began so. It is read and left out of the tree, as the package layer reads a manifest, so that a part that has one is read as
    /// one that has none and the DOCTYPE is no content. Any other DTD, and a DOCTYPE in any other part, is refused as ever, and the part is compared as bytes.
    pub doctype_parts: &'static [&'static str],
}

/// A set of children whose order among themselves has no meaning under one parent ([`Rules::unordered`]).
#[derive(Debug, Clone, Copy)]
pub struct Unordered {
    pub parent: Name,
    pub children: &'static [Name],
}

/// Children that are the same as none when they hold nothing, under one parent ([`Rules::absent_when_empty_under`]).
#[derive(Debug, Clone, Copy)]
pub struct EmptyUnder {
    pub parent: Name,
    pub children: &'static [Name],
}

/// Children that count as nothing under one parent ([`Rules::ignored_children`]).
#[derive(Debug, Clone, Copy)]
pub struct IgnoredUnder {
    pub parent: Name,
    pub children: &'static [Name],
}

/// Names that are free ([`Rules::free_names`], for the automatic styles of an OpenDocument drawing).
///
/// A document may hold, in a `container` that is a child of its root, **definitions**: children that are one of [`FreeNames::definitions`], each with a name (the attribute
/// [`FreeNames::name`]) and, for a kind that has one, a family (the attribute [`Definition::family`]). Elsewhere in the document, **references** (an attribute of
/// [`FreeNames::references`], on the elements its entry says) name a definition by its kind, its family and its name. The check compares a definition by what it says without its
/// name, and a reference by the definition it names, so that two definitions with the same content under two names are the same, and a reference to the one is the same as a
/// reference to the other.
///
/// * **What is renamed.** A definition whose kind, family and name no other definition of the container has, and whose content (every attribute but the name, and every child, read
///   as the whole check reads it) is the content of a definition of the other side. It is read as `\u{4}` and the number of its content, and so is every reference to it **that asks for
///   that kind and that family** (the first entry of [`FreeNames::references`] whose attribute and element match says which: a reference that asks for another family, as a
///   `draw:style-name` that asks for a graphic style does of a paragraph style of the same name, is not a reference to it and is compared as written).
/// * **What is not.** A definition with no match on the other side keeps its name, so that a style whose property changed is one difference in that style, as before; a name two
///   definitions of one kind and family hold, a definition with no name or no unique one, a document with two containers, and a name that no definition has are compared as
///   written; and a name inside the container, or inside an element of [`FreeNames::scopes`] (an embedded document, whose names are its own), is compared as written.
/// * **What it costs.** The container is weighed before anything is built for it (`MAX_NAMED_BYTES`; past it every name is compared as written, which reports more and never calls
///   different content the same), and then the content of each definition is written out once, in a form that is kept for the first document's alone, so that the work is linear in
///   the container and the memory is less than what it weighs.
#[derive(Debug, Clone, Copy)]
pub struct FreeNames {
    /// The container of definitions, a child of the root of the document.
    pub container: Name,
    /// The kinds of definition, as elements of the container.
    pub definitions: &'static [Definition],
    /// The attribute that holds a definition's name.
    pub name: Name,
    /// The references, in the order they are tried.
    pub references: &'static [Reference],
    /// The references **inside a definition** to another definition (an automatic style that names its parent, its next style or its list style), tried in the order given; `on` is the
    /// element of the definition they are read on (its own, or one below it). Resolved recursively as the shapes' are, to what the definition they name says: a chain
    /// that is circular, or more than [`MAX_CHAIN`](crate::canon::MAX_CHAIN) definitions long, is compared as written, and so is every definition that reaches one.
    pub definition_references: &'static [Reference],
    /// Elements, below the root, whose names are their own: neither a definition nor a reference inside one is read.
    pub scopes: &'static [Name],
}

/// A kind of definition: its element, and the attribute that holds its family (none for a kind that has no family).
#[derive(Debug, Clone, Copy)]
pub struct Definition {
    pub element: Name,
    pub family: Option<Name>,
}

/// An attribute that names a definition ([`FreeNames::references`]): on the element `on` (any element when none), what it names is a definition of one of the kinds `takes` (a name that
/// is the name of a definition of more than one of them is not told, and is compared as written). With `list`, the value is a list of names separated by white space, and each is
/// read: the ones that name a definition as its class, the others as written.
#[derive(Debug, Clone, Copy)]
pub struct Reference {
    pub attr: Name,
    pub on: Option<Name>,
    pub takes: &'static [Takes],
    pub list: bool,
}

/// What a reference asks for: a definition of the kind `element`, with the family `family` (`""` for a kind with none, or [`SAME_FAMILY`](crate::canon::SAME_FAMILY) in [`FreeNames::definition_references`]: the
/// family of the definition the reference is in).
#[derive(Debug, Clone, Copy)]
pub struct Takes {
    pub element: Name,
    pub family: &'static str,
}

/// A kind of part that is the same as no part when it holds nothing ([`Rules::parts_absent_when_empty`]): parts whose name `named` accepts, with the root `root`.
#[derive(Debug, Clone, Copy)]
pub struct EmptyPart {
    /// Whether a part's name, as the entry gives it, is of the kind: the format's own rule for its name (OPC names a relationships part `_rels/<source>.rels`,
    /// and a VSDX package gives `diacraft_opc::name::is_rels_part`). It must not panic on any name.
    pub named: fn(&str) -> bool,
    /// The root such a part has, by the namespace its own declarations bind.
    pub root: Name,
    /// Children of the root that are no content when they hold nothing themselves (as [`Rules::absent_when_empty`] reads it, [`Rules::ignored_attributes`] counting as
    /// nothing): ODF's `office:settings` of `settings.xml` and `office:meta` of `meta.xml` (an empty part counts as absent). Any other child, and one of these
    /// that holds something, is content. A kind with none lists none.
    pub children: &'static [Name],
}

impl Rules {
    /// No rule at all: everything in order, everything as written.
    pub const NONE: Rules = Rules {
        keyed: &[],
        numbers: &[],
        lengths: &[],
        qnames: &[],
        paragraphs: &[],
        exact_text: &[],
        absent_when_empty: &[],
        absent_when_empty_under: &[],
        unordered: &[],
        parts_absent_when_empty: &[],
        ignored_attributes: &[],
        ignored_children: &[],
        ignored_when_extra: &[],
        twinned: &[],
        free_names: &[],
        placed: &[],
        identified_by: &[],
        doctype_parts: &[],
    };
}
