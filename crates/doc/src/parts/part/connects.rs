//! The `Connect` elements of a page or master part.

use crate::parts::package::{Ext, Kept};
use crate::sheet::raw::RawAttrs;
use std::sync::Arc;

/// A `Connect` element: one connection between two shapes. MS-VSDX calls them unused; the sample files
/// routing oracle reads them, and DiaCraft keeps them in step with what a connector's cells say.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Connect {
    pub from_sheet: u32,
    pub from_cell: Option<Arc<str>>,
    pub from_part: Option<u32>,
    pub to_sheet: u32,
    pub to_cell: Option<Arc<str>>,
    pub to_part: Option<u32>,
    pub raw: RawAttrs,
    /// What the element holds that no field reads, tagged by format; see [`crate::package`].
    pub ext: Ext<Kept>,
    /// A record DiaCraft worked out on open from a glue formula that no element of the file records ( [`crate::formula_glue`]).
    /// Everything that reads connections reads it as it reads the file's, and **no writer stores it**: see
    /// [`Connects::written`]. An edit that glues the end again makes a record of its own in its place.
    pub derived: bool,
}

/// The `Connect` elements of a page or master part. A shared list: a page's `Connects` are copied by an edit only if the edit is to them,
/// so a snapshot of a page with a million of them (100 KB deflated) costs one pointer, not 62 MB.
/// Cheap to clone, and a null pointer when there are none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Connects(Option<Arc<Vec<Connect>>>);

impl Connects {
    /// No connects.
    pub fn new() -> Connects {
        Connects(None)
    }

    /// These connects, in this order.
    pub fn from_vec(connects: Vec<Connect>) -> Connects {
        if connects.is_empty() { Connects(None) } else { Connects(Some(Arc::new(connects))) }
    }

    /// How many.
    pub fn len(&self) -> usize {
        self.0.as_ref().map_or(0, |list| list.len())
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The connect at `at`.
    pub fn get(&self, at: usize) -> Option<&Connect> {
        self.0.as_ref().and_then(|list| list.get(at))
    }

    /// The connects in order.
    pub fn iter(&self) -> std::slice::Iter<'_, Connect> {
        self.0.as_ref().map_or_else(|| [].iter(), |list| list.iter())
    }

    /// The list behind the pointer it is shared by: a snapshot of the page holds the same one, and a count of the memory a model holds counts it once. `None` when there are none.
    pub fn shared_list(&self) -> Option<&Arc<Vec<Connect>>> {
        self.0.as_ref()
    }

    /// Adds a connect after the others. Copies the list first if a snapshot shares it.
    pub fn push(&mut self, connect: Connect) {
        Arc::make_mut(self.0.get_or_insert_with(|| Arc::new(Vec::new()))).push(connect);
    }

    /// The records a writer stores: every one but the derived ([`Connect::derived`]), in order. The very list, shared, when none is derived.
    pub fn written(&self) -> Connects {
        match &self.0 {
            Some(list) if list.iter().any(|c| c.derived) => list.iter().filter(|c| !c.derived).cloned().collect(),
            _ => self.clone(),
        }
    }

    /// Whether any record is derived ([`Connect::derived`]).
    pub fn has_derived(&self) -> bool {
        self.iter().any(|c| c.derived)
    }

    /// Whether this is the very list `other` is: nothing was copied between them.
    pub fn shares_with(&self, other: &Connects) -> bool {
        match (&self.0, &other.0) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        }
    }
}

impl FromIterator<Connect> for Connects {
    fn from_iter<I: IntoIterator<Item = Connect>>(iter: I) -> Connects {
        Connects::from_vec(iter.into_iter().collect())
    }
}

impl<'a> IntoIterator for &'a Connects {
    type Item = &'a Connect;
    type IntoIter = std::slice::Iter<'a, Connect>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
