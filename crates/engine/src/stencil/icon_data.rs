//! **The published icon data**: the outlines the built-in icon stencils are made from, as `cargo xtask icons` writes them from the pinned lists of
//! `assets/icons/` (`docs/development.md`). Nothing here is read from a file or fetched: the data is Rust, generated, checked into the repository and
//! held the same by `cargo xtask icons --check`.
//!
//! **One definition for each icon file.** A file is listed once in its set's list and has one [`IconDef`] here, named after it (`outline/dice-5.svg` is
//! [`tabler::DICE_5`]). A stencil that shows an icon refers to that definition: two masters that show one icon refer to the one definition, each with its
//! own id, name, size, GUID and metadata, which its family gives. The definition's own id, name and GUID name the icon, not a master.
//!
//! **No geometry is made here.** The data is static, so a listing or a search of a stencil that shows icons reads none of it; a master's `Geometry` is
//! made from its definition only when the master is built.

/// Tabler Icons (outline, MIT; `assets/icons/tabler/`, the notice in `NOTICE`).
pub(crate) mod tabler {
    #![allow(clippy::approx_constant, clippy::excessive_precision, reason = "generated shares of a view box, written with nine decimals")]

    use crate::iconset::{IconDef, IconPath, IconSeg};

    include!("icon_data/tabler.rs");

    /// The definition of the icon whose id is `id` (`tabler.dice-5`).
    #[cfg_attr(not(test), expect(dead_code, reason = "read by the icon data's tests"))]
    pub(crate) fn by_id(id: &str) -> Option<&'static IconDef> {
        TABLER.iter().copied().find(|def| def.id == id)
    }
}

/// The Kubernetes icon set (filled, Apache-2.0; `assets/icons/kubernetes/`, the notice in `NOTICE`). Kubernetes is a registered trademark of The Linux
/// Foundation.
pub(crate) mod kubernetes {
    #![allow(clippy::approx_constant, clippy::excessive_precision, reason = "generated shares of a view box, written with nine decimals")]

    use crate::iconset::{FilledIcon, IconForm, IconLabel, IconLayer, IconPath, IconSeg, LabelAnchor};

    include!("icon_data/kubernetes.rs");

    /// The definition of the icon whose id is `id` (`kubernetes.pod`).
    #[cfg_attr(not(test), expect(dead_code, reason = "read by the icon data's tests"))]
    pub(crate) fn by_id(id: &str) -> Option<&'static FilledIcon> {
        KUBERNETES.iter().copied().find(|def| def.id == id)
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/stencil/icon_data/tests.rs"]
mod tests;
