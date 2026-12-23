//! The eight children of `office:document`, in the order.

/// The eight children of `office:document`, in the order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Child {
    Meta,
    Settings,
    Scripts,
    FontFaceDecls,
    Styles,
    AutomaticStyles,
    MasterStyles,
    Body,
}

impl Child {
    /// The child an office-namespace element named `local` is.
    pub(crate) fn of(local: &str) -> Option<Child> {
        Some(match local {
            "meta" => Child::Meta,
            "settings" => Child::Settings,
            "scripts" => Child::Scripts,
            "font-face-decls" => Child::FontFaceDecls,
            "styles" => Child::Styles,
            "automatic-styles" => Child::AutomaticStyles,
            "master-styles" => Child::MasterStyles,
            "body" => Child::Body,
            _ => return None,
        })
    }

    /// Its place in the order, from 0.
    pub(crate) fn rank(self) -> usize {
        self as usize
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/package/flat/child/tests.rs"]
mod tests;
