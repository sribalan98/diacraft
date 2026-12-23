//! The namespaces of the legacy XML formats, and what each means.

/// The core namespaces: the 2003 edition's, the one the 2007 reference prints, and the 2002 edition's. A document with no namespace at all is a 2002 one.
const CORE: [&str; 3] = [
    "http://schemas.microsoft.com/visio/2003/core", // brand-ok: a namespace the format defines
    "http://schemas.microsoft.com/visio/2007/core", // brand-ok: a namespace the format defines
    "urn:schemas-microsoft-com:office:visio",       // brand-ok: a namespace the format defines
];

/// The namespaces later editions put their new cells in, beside the core ones: the 2007 edition's, the 2010 edition's, and a third spelling of the 2010
/// one that a file may hold.
const EXTENSION: [&str; 3] = [
    "http://schemas.microsoft.com/visio/2006/extension", // brand-ok: a namespace the format defines
    "http://schemas.microsoft.com/office/visio/2010/extension", // brand-ok: a namespace the format defines
    "http://schemas.microsoft.com/office/visio/2009/7/extension", // brand-ok: a namespace the format defines
];

/// Which vocabulary an element belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Space {
    Core,
    Extension,
    /// Another program's, or a prefix nothing binds.
    Foreign,
}

impl Space {
    /// The vocabulary the namespace `uri` names, compared as text. The reference prints the names with `https://` too.
    pub(crate) fn of(uri: Option<&str>) -> Space {
        let Some(uri) = uri.filter(|uri| !uri.is_empty()) else { return Space::Core };
        let named = |known: &&str| uri == *known || uri.strip_prefix("https:").is_some_and(|rest| known.strip_prefix("http:") == Some(rest));
        if CORE.iter().any(named) {
            Space::Core
        } else if EXTENSION.iter().any(named) {
            Space::Extension
        } else {
            Space::Foreign
        }
    }

    pub(crate) fn is_ours(self) -> bool {
        self != Space::Foreign
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/vdx/src/ns/space/tests.rs"]
mod tests;
