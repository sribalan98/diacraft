//! An element with the namespaces in force inside it and the vocabulary it is in.

use diacraft_container::xml::El;
use diacraft_sheetxml::ns::{MAX_PREFIXES_PER_ELEMENT, Scope};

use crate::error::Error;
use crate::limits::MAX_NAMESPACE_STEPS;

use super::{Names, Space};

/// An element with the namespaces in force inside it and the vocabulary it is in.
///
/// While one is held, the prefixes its element declares stay among the open ones that each name's prefix is looked for in. A reader that goes through many
/// elements beside each other so holds one of them at a time, and keeps the [`El`] of those it needs later.
pub(crate) struct At<'a> {
    pub(crate) el: &'a El,
    scope: Scope<Names>,
    pub(crate) space: Space,
}

impl<'a> At<'a> {
    pub(crate) fn root(el: &'a El) -> Result<At<'a>, Error> {
        At::enter(&Scope::empty(), el)
    }

    fn enter(scope: &Scope<Names>, el: &'a El) -> Result<At<'a>, Error> {
        let declared = el.attrs.iter().filter(|(name, _)| name.starts_with("xmlns:")).count();
        if declared > MAX_PREFIXES_PER_ELEMENT {
            return Err(Error::too_many(MAX_PREFIXES_PER_ELEMENT, "namespace prefixes on one element"));
        }
        let scope = scope.enter(el);
        let space = scope.classify(el, Space::of);
        if usize::try_from(scope.lookup_steps()).unwrap_or(usize::MAX) > MAX_NAMESPACE_STEPS {
            return Err(Error::too_many(MAX_NAMESPACE_STEPS, "steps to find the namespace of each name"));
        }
        Ok(At { el, scope, space })
    }

    /// The elements inside this one, in order. Each is open only while it is held.
    pub(crate) fn children(&self) -> impl Iterator<Item = Result<At<'a>, Error>> + '_ {
        self.el.elements().map(|child| At::enter(&self.scope, child))
    }

    /// The elements inside this one that hold a drawing's look, in order. Each is open only while it is held.
    pub(crate) fn looks(&self) -> impl Iterator<Item = Result<At<'a>, Error>> + '_ {
        self.children().filter(|child| !child.as_ref().is_ok_and(|child| child.space != Space::Looks))
    }

    /// The first element inside this one that holds a drawing's look and is called `name`.
    pub(crate) fn look(&self, name: &str) -> Result<Option<At<'a>>, Error> {
        self.looks().find(|look| !look.as_ref().is_ok_and(|look| look.name() != name)).transpose()
    }

    pub(crate) fn name(&self) -> &'a str {
        self.el.local()
    }

    pub(crate) fn attr(&self, name: &str) -> Option<&'a str> {
        self.el.attr(name)
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/graphml/src/ns/at/probes.rs"]
mod probes;

#[cfg(test)]
#[path = "../../../../unit-tests/crates/graphml/src/ns/at/tests.rs"]
mod tests;
