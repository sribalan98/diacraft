//! **A page or master part whose root bound the prefix `r` to another namespace than the relationships one** (a file may bind it to the package relationships namespace), while the part is made, until it is dropped.

use diacraft_doc::Kept;

use super::FOREIGN_R;

/// **A page or master part whose root bound the prefix `r` to another namespace than the relationships one** (a file may bind it to the package
/// relationships namespace), while the part is made, until it is dropped. What the part keeps below its root that is spelt `r:` means what it meant in the file
/// only under the file's binding, so the root keeps it (`model::root_el`), and each `Rel` the writer makes declares `r` for itself (`rel_el`, `rel_el_with`):
/// a reader finds its relationship by the namespace, and the file's spelling keeps its own.
pub(in crate::write) struct ForeignR {
    outer: bool,
}

impl ForeignR {
    /// Starts a part whose root held `kept` (what the reader held of it, the prefixes it declared among it).
    pub(in crate::write) fn enter(kept: Option<&Kept>) -> ForeignR {
        let foreign = kept.and_then(|k| k.raw.get("xmlns:r")).is_some_and(|uri| uri != crate::ns::NS_REL);
        ForeignR { outer: FOREIGN_R.with(|f| f.replace(foreign)) }
    }

    /// Starts a part that is patched, whose root binds `r` to another namespace than the relationships one when `foreign` (a picture new to a page part names a relationship from it).
    pub(in crate::write) fn enter_foreign(foreign: bool) -> ForeignR {
        ForeignR { outer: FOREIGN_R.with(|f| f.replace(foreign)) }
    }

    /// Whether the part being made is one.
    pub(in crate::write) fn active() -> bool {
        FOREIGN_R.with(std::cell::Cell::get)
    }
}

impl Drop for ForeignR {
    fn drop(&mut self) {
        FOREIGN_R.with(|f| f.set(self.outer));
    }
}
