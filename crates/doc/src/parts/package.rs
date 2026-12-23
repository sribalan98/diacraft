//! Format tags, the extension slot, and the package-level data the model holds beside its cells.
//!
//! The model is the only record of a drawing that came from a foreign file, so everything that file holds and no field rebuilds has a home here, as
//! plain data with no parsing and no I/O (`docs/design/native-format.md`, "Where a construct goes"). Each format's data is tagged and never overrides
//! a cell. The `raw` and `passthrough` fields (and [`crate::TextPart::Raw`]) are VSDX's, ODF's kept markup and held values are the
//! [`odf`](crate::odf) side of each object's [`Ext`] slot, and what a newer DiaCraft wrote and this build does not know is the `native` side, which
//! no writer of either format emits. A part is tagged by [`Format`]. The VSDX reader fills [`Format::Vsdx`] parts, [`VsdxHeld`], the `vsdx` side and
//! the part names; the `.odg` reader fills [`Format::Odf`] parts and the `odf` side; the `.diacraft` reader fills [`Format::Native`] parts and the
//! `native` side. Each model writer writes its own format's data natively and sends the other's to its carrier.

mod ext;
mod judge;
mod part;
mod vsdx_held;

pub use ext::{Ext, ExtData, ExtSide, VsdxRest};
pub use judge::{VSDX_OBJECT_FOLDERS, is_macro_name, is_macro_part, is_object_part, odf_role_of};
pub use part::{CustomProp, Format, KEPT_BLOB, Part, PartRole};
pub use vsdx_held::{ContentTypeRow, DIACRAFT_APPLICATION, VsdxHeld};

use std::sync::Arc;

use crate::sheet::raw::{Passthrough, RawAttrs};

/// The most parts a document holds in [`crate::Document::parts`]: 50,000, the package cap on entries. A project rule (the native format's global
/// constraints); checked at the door by [`crate::Document::check_limits`].
pub const MAX_PARTS: usize = 50_000;

/// Attributes and child nodes the model has no field for: the pair [`RawAttrs`] and [`Passthrough`] that `raw` and `passthrough` fields hold, kept together
/// under one tag.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kept {
    /// The attributes, in file order.
    pub raw: RawAttrs,
    /// The child nodes, each at its place among its siblings.
    pub kept: Passthrough,
}

/// One relationship of the package: where it comes from, its ID, type, target and whether the target is outside the package. Filled by the VSDX reader
/// (a package's and its parts' relationships) and the `.odg` reader (a manifest's rows), written back by the writer of the same format.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rel {
    /// The part the relationship comes from (the package itself is `/`).
    pub source: Arc<str>,
    /// Its ID (`rId1`), compared ASCII case-insensitively as OPC compares them.
    pub id: Arc<str>,
    /// Its type (a URI), verbatim.
    pub kind: Arc<str>,
    /// Its target, verbatim.
    pub target: Arc<str>,
    /// `TargetMode="External"`.
    pub external: bool,
}
