//! The namespaces of the format, and where an element stands in them.

mod legacy;
mod space;

use diacraft_container::xml::El;
use diacraft_sheetxml::ns;

use crate::error::Error;

pub(crate) use legacy::Legacy;
pub(crate) use space::Space;

/// The root element of the format.
pub(crate) const ROOT: &str = "VisioDocument"; // brand-ok: the root element the format defines

/// The namespaces in force at an element.
pub(crate) type Scope = diacraft_sheetxml::Scope<Legacy>;

/// The scope inside `el`, and the vocabulary `el` is in. An element that declares more prefixes than any writer does is refused: each is held while its
/// children are read.
pub(crate) fn enter(sc: &Scope, el: &El) -> Result<(Scope, Space), Error> {
    let declared = el.attrs.iter().filter(|(name, _)| name.starts_with("xmlns:")).count();
    if declared > ns::MAX_PREFIXES_PER_ELEMENT {
        return Err(Error::TooMuch { what: "namespace prefixes on one element", most: ns::MAX_PREFIXES_PER_ELEMENT as u64 });
    }
    let inside = sc.enter(el);
    let space = inside.classify(el, Space::of);
    Ok((inside, space))
}

/// Whether `el` is a root of the format, whatever edition wrote it.
pub(crate) fn is_root(el: &El) -> bool {
    el.is(ROOT) && enter(&Scope::empty(), el).is_ok_and(|(_, space)| space == Space::Core)
}
