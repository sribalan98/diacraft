//! What the model has no typed place for, kept as the file had it: unknown attributes ([`RawAttrs`]) and unknown or unused elements, comments and
//! processing instructions ([`Passthrough`]).
//!
//! An attribute or element the model does not understand survives a save, at its place among its siblings and in its order.
//! What the model has typed fields for (an `ID`, a `Master`, an `F`) is read into them; what MS-VSDX calls unused (`OriginalID`,
//! `IsCustomName`, `Icon`, `ViewScale`) and what no one knows (a foreign-namespace attribute, a `Tab` element under `Tabs`, `<?NewValue V?>`) are
//! kept here, in file order. An attribute its typed field could not hold (an `ID` of 4294967296) is kept here as the text
//! it was, and the field holds the nearest value its type allows: the entry is the file's truth, and a writer gives it back as it is. A reader
//! applies the caps of element depth 200, a part's size before it builds these, so a [`RawElement`] is never deeper than a
//! part's XML may be.

mod passthrough;

pub use passthrough::{Passthrough, Placed, RawElement, RawNode};

use std::sync::Arc;

/// A list of attribute `(name, value)` pairs in file order, names with their prefix as written. Cheap to clone and empty
/// (a null pointer) for the common case of none.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct RawAttrs(Option<Arc<AttrList>>);

/// Attribute `(name, value)` pairs.
pub(crate) type AttrList = Vec<(Arc<str>, Arc<str>)>;

impl RawAttrs {
    /// No attributes.
    pub fn new() -> RawAttrs {
        RawAttrs(None)
    }

    /// The attributes, in this order.
    pub fn from_pairs<N: AsRef<str>, V: AsRef<str>>(pairs: impl IntoIterator<Item = (N, V)>) -> RawAttrs {
        let list: AttrList = pairs.into_iter().map(|(n, v)| (Arc::from(n.as_ref()), Arc::from(v.as_ref()))).collect();
        if list.is_empty() { RawAttrs(None) } else { RawAttrs(Some(Arc::new(list))) }
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.0.as_ref().is_none_or(|list| list.is_empty())
    }

    /// How many.
    pub fn len(&self) -> usize {
        self.0.as_ref().map_or(0, |list| list.len())
    }

    /// The pairs, in file order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0.iter().flat_map(|list| list.iter()).map(|(n, v)| (&**n, &**v))
    }

    /// The first attribute called `name`, matched exactly (attribute names are case-sensitive in XML).
    pub fn get(&self, name: &str) -> Option<&str> {
        self.iter().find(|(n, _)| *n == name).map(|(_, v)| v)
    }

    /// The list behind the pointer it is shared by: a copy of these attributes holds the same one, and a count of the memory a model holds counts it once (`Arc::as_ptr`). `None` when
    /// there are none.
    pub fn shared_list(&self) -> Option<&Arc<AttrList>> {
        self.0.as_ref()
    }

    /// Adds an attribute after the others. Copies the list first if another copy of this one shares it.
    pub fn push(&mut self, name: &str, value: &str) {
        let list = self.0.get_or_insert_with(|| Arc::new(Vec::new()));
        Arc::make_mut(list).push((Arc::from(name), Arc::from(value)));
    }
}

/// An element or attribute name without its prefix.
pub fn local_name(name: &str) -> &str {
    name.rsplit_once(':').map_or(name, |(_, local)| local)
}
