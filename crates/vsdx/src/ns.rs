//! Which namespace an element is in, so that an element of another vocabulary is never read as a VSDX one.
//!
//! `opc`'s tree keeps names as written (`x:note`) and resolves no namespace, and a reader that matched by local name would take a third party's
//! `<x:Shape xmlns:x="urn:z">` for a shape (shows foreign elements among a shape's children). So the reader keeps a [`Scope`]:
//! the default namespace and the prefixes in force, each element's own `xmlns` declarations applied when it is entered. An element is **VSDX's** when its
//! namespace is either of the two the specs name ([`NS_2012`] and [`NS_2011`]) or **none at all**: a part with no default
//! namespace is read as VSDX's, which is more than the specs ask (a labelled choice: a hand-written part is read, and the report counts such parts). The walk
//! of the scope's frames and its cost bound are `diacraft-sheetxml`'s, since the sheet codec asks the same question of every cell and section; this crate's
//! are [`VsdxVocabulary`], which says which namespaces are VSDX's, and [`ScopeExt`], which names an element's namespace as an [`Ns`] and finds a relationship id.
//!
//! The relationship types that the reader and the writers both name are here too: a base and a word ([`rel_type`]).

mod vsdx_vocabulary;

pub(crate) use vsdx_vocabulary::VsdxVocabulary;

use diacraft_opc::xml::El;

/// The namespace every sample uses.
pub(crate) const NS_2012: &str = "http://schemas.microsoft.com/office/visio/2012/main"; // brand-ok: a namespace the format defines
/// The namespace Microsoft's documents state. No sample uses it.
pub(crate) const NS_2011: &str = "http://schemas.microsoft.com/office/visio/2011/1/core"; // brand-ok: a namespace the format defines
/// The relationships namespace, which `r:id` is in.
pub(crate) const NS_REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

/// The namespace of a relationships part (ECMA-376 Part 2, 9.3).
pub(crate) const NS_RELS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";

/// The markup compatibility namespace: `mc:Ignorable`, `mc:MustUnderstand`, `mc:AlternateContent`.
pub(crate) const NS_MC: &str = "http://schemas.openxmlformats.org/markup-compatibility/2006";

/// The base of the relationship types that the format defines, such as `page`.
pub(crate) const VIS: &str = "http://schemas.microsoft.com/visio/2010/relationships/"; // brand-ok: a URI the format defines
/// The base of the Office relationship types, such as `theme`.
pub(crate) const OD: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/";
/// The base of the package's metadata relationship types, such as `core-properties`.
pub(crate) const PK: &str = "http://schemas.openxmlformats.org/package/2006/relationships/metadata/";
/// The relationship type of a picture.
pub(crate) const IMAGE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";
/// The relationship type of a thumbnail.
pub(crate) const THUMBNAIL: &str = "http://schemas.openxmlformats.org/package/2006/relationships/metadata/thumbnail";
/// The kinds of target that a removed row takes with it, when only that row reached the part.
pub(crate) const REMOVABLE_TARGETS: [&str; 4] = ["/image", "/oleObject", "/package", "/activeXControlBinary"];

/// The vocabulary of a part, or of an element.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ns {
    /// `http://schemas.microsoft.com/office/visio/2012/main`.
    Main2012,
    /// `http://schemas.microsoft.com/office/visio/2011/1/core`.
    Core2011,
    /// No namespace at all.
    None,
    /// Any other.
    Other,
}

/// What a [`Scope`] says in this crate's words.
pub(crate) trait ScopeExt {
    /// The namespace of `el`, which must be the element this scope was entered for. An unbound prefix is no namespace we know: `Ns::Other`.
    fn ns_of(&self, el: &El) -> Ns;

    /// The `r:id` of `el`: the attribute whose local name is `id` and whose prefix is bound to the relationships namespace. A file may
    /// bind another prefix to that namespace, and `r` to something else.
    fn rel_id<'a>(&self, el: &'a El) -> Option<&'a str>;

    /// Whether the attribute `name` is a relationship id here: its local name is `id` and its prefix is bound to the relationships namespace.
    fn is_rel_id_attr(&self, name: &str) -> bool;
}

/// The namespaces in force at an element, and the vocabulary they are read in.
pub(crate) type Scope = diacraft_sheetxml::Scope<VsdxVocabulary>;

impl Ns {
    fn of(uri: Option<&str>) -> Ns {
        match uri {
            None | Some("") => Ns::None,
            Some(NS_2012) => Ns::Main2012,
            Some(NS_2011) => Ns::Core2011,
            Some(_) => Ns::Other,
        }
    }

    /// Whether the reader reads an element of this namespace as its own.
    pub(crate) fn is_ours(self) -> bool {
        !matches!(self, Ns::Other)
    }
}

impl ScopeExt for Scope {
    fn ns_of(&self, el: &El) -> Ns {
        self.classify(el, Ns::of)
    }

    fn rel_id<'a>(&self, el: &'a El) -> Option<&'a str> {
        el.attrs.iter().find(|(k, _)| self.is_rel_id_attr(k)).map(|(_, v)| v.as_str())
    }

    fn is_rel_id_attr(&self, name: &str) -> bool {
        self.is_attr_in(name, "id", NS_REL)
    }
}

/// The vocabulary a namespace URI names.
pub(crate) fn ns_of_uri(uri: &str) -> Ns {
    Ns::of(Some(uri))
}

/// The relationship type that is `word` under `base`: [`VIS`], [`OD`] or [`PK`].
pub(crate) fn rel_type(base: &str, word: &str) -> String {
    format!("{base}{word}")
}
