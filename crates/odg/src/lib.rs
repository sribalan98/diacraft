//! DiaCraft's OpenDocument drawing format (`/`, the `odg-` pages): the `.odg` package, its reader, its writers and a comparison.
//!
//! * [`sniff`] tells a drawing from a template ([`Variant`]), and [`Package::read`] reads a package whole.
//! * [`read()`] makes a [`diacraft_doc::Document`] and a [`ReadReport`], whose [`ShapeIndex`] maps each shape back to its element.
//! * [`write_with`] splices an edit into a package or writes a drawing from the model alone; [`copy_unchanged`] is an unedited save.
//! * [`diff_packages`] compares two packages element by element, and [`compare_content`] says whether they hold the same content.
//! * `ext` carries what ODF cannot say (`docs/diacraft-format.md` 7.3).
//!
//! Nothing panics, every loop is bounded and counted ([`Work`], [`ReadWork`], [`DiffWork`]), and every error has a [`class`](OdgError::class). No
//! file is opened and nothing is run or decrypted: macros, scripts and signatures are bytes.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![cfg_attr(test, allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss, reason = "test numbers are small"))]
// Kani's pinned nightly provides safe, zero-copy ASCII arrays for the field harnesses.
#![cfg_attr(kani, feature(ascii_char))]

pub mod limits;
pub mod package;
pub mod write;

pub(crate) mod compare;
mod delmarkers;
mod error;
mod ext;
mod extrusion;
#[cfg(not(test))]
mod fault;
mod figures;
mod given;
mod index;
mod lang;
mod ns;
mod read;
mod report;
mod sections;
mod vocab;

pub use compare::canon::{CANON_RULES, compare_content, compare_content_counted};
pub use compare::diff;
pub use compare::diff::{
    DiffCounts, DiffWork, ElementChange, ElementPath, HeaderChange, Moved, PackageDiff, PartDiff, Unparsed, diff_packages, diff_packages_counted,
};
pub use diacraft_container::Work;
pub use diacraft_container::zip::{CopyAccount, Dropped};
pub use error::{ErrorKind, LimitKind, MimetypeFault, Missing, OdgError, Warning};
pub use ext::connects::{EndGlue, glued_ends};
pub use ext::docfile::groups_needing_a_key;
pub use extrusion::CELLS as EXTRUSION_CELLS;
pub use figures::Figures;
pub use given::{GivenName, GroupDrawn};
pub use index::{
    ITEM_BYTES as MODEL_ITEM_BYTES, OriginalPackage, PageShapes, PageSource, ReadCost, ShapeIndex, TREE_NODE_BYTES as PARSED_TREE_NODE_BYTES,
};
pub use limits::Limits;
pub use package::data::{PackageData, read_package_data};
pub use package::flat::Form;
pub use package::{Manifest, ManifestEntry, Package, copy_unchanged, copy_unchanged_counted, part_label};
pub use read::document::comments::is_annotation_attribute;
pub use read::{TEXT_OBJECT_ROW, read, read_partial};
pub use report::{CarryReport, NOT_KEPT_HEAD, NOT_KEPT_LINE_CHARS, ReadReport, ReadWork, Stats};
pub use write::{
    GroupFigures, GroupSides, HiddenText, PatternTile, SaveNote, ShownEffects, TileRepeat, WriteError, WriteOptions, WriteWork, Written, file_order,
    group_frame_reads_back, model_refusal, rows_are_listed_glue, without_carried_objects, write_counted, write_with,
};

/// What an OpenDocument drawing package is, by its media type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Variant {
    /// `application/vnd.oasis.opendocument.graphics`: a drawing, `.odg`.
    Drawing,
    /// `application/vnd.oasis.opendocument.graphics-template`: a drawing template, `.otg`.
    Template,
}

impl Variant {
    /// The variant whose media type is exactly `media_type`, or `None`.
    pub fn from_media_type(media_type: &str) -> Option<Variant> {
        match media_type {
            package::DRAWING_MEDIA_TYPE => Some(Variant::Drawing),
            package::TEMPLATE_MEDIA_TYPE => Some(Variant::Template),
            _ => None,
        }
    }

    /// The media type.
    pub fn media_type(self) -> &'static str {
        match self {
            Variant::Drawing => package::DRAWING_MEDIA_TYPE,
            Variant::Template => package::TEMPLATE_MEDIA_TYPE,
        }
    }

    /// The file extension, without its dot: `odg` or `otg`.
    pub fn extension(self) -> &'static str {
        match self {
            Variant::Drawing => "odg",
            Variant::Template => "otg",
        }
    }
}

/// Whether `bytes` are an OpenDocument drawing or drawing template, by what the package says it is: the manifest's root row, else the
/// `mimetype` entry. `None` for anything else: another OpenDocument type, a ZIP that is not an OpenDocument package, a flat
/// `.fodg`, or bytes that are not a ZIP. Only the archive's directory, the manifest and `mimetype` are read, within the default
/// limits, and a package that is encrypted is still told by its manifest, so that its reader can say why it does not open.
pub fn sniff(bytes: &[u8]) -> Option<Variant> {
    sniff_form(bytes).map(|(variant, _)| variant)
}

/// [`sniff`], and the [`Form`] the drawing is written in: a package, or a flat `.fodg`. A flat file is told by its first bytes alone
/// (the root's start tag within the first 64 KiB, by its namespace), so a flat drawing whose `office:mimetype` is another kind of document is `None`, and one
/// that says nothing this crate knows is a [`Variant::Drawing`], which [`read()`] decides.
pub fn sniff_form(bytes: &[u8]) -> Option<(Variant, Form)> {
    match Form::of(bytes) {
        Form::Flat => package::flat::head(bytes).and_then(|head| head.claim.variant()).map(|variant| (variant, Form::Flat)),
        Form::Package => {
            package::sniff_media(bytes, &Limits::default()).ok().flatten().and_then(|t| Variant::from_media_type(&t)).map(|v| (v, Form::Package))
        }
    }
}

/// What [`copy_unchanged`] makes of the package in `bytes`, without writing it (the container's
/// [`copy_account`](diacraft_container::zip::copy_account)): how many entries keep their headers byte for byte and how many are copied
/// under headers written anew, whether the directory lists the entries in another order than they lie, and the bytes the copy leaves out,
/// by why ([`Dropped`]: bytes no header announces, the directory's bytes after its last row, the ZIP64 end records, the comment, bytes
/// after the end record). The copy is the file, byte for byte, exactly when [`CopyAccount::is_exact`].
///
/// The archive's directory is read within `limits` as [`copy_unchanged`] reads it, every row kept (the package's own rules about names
/// and the manifest refuse more, never less), and nothing is inflated; what does not read is the error the archive gives.
pub fn copy_account(bytes: &[u8], limits: &Limits) -> Result<CopyAccount, OdgError> {
    copy_account_counted(bytes, limits, &mut Work::default())
}

/// [`copy_account`], adding what it cost to `work`: the archive's directory as it is read, and the records of the local headers' extra fields
/// the account looked through ([`Work::local_extra_records`]).
pub fn copy_account_counted(bytes: &[u8], limits: &Limits, work: &mut Work) -> Result<CopyAccount, OdgError> {
    let mut judge = diacraft_container::zip::Plain::new(&limits.container);
    let archive = diacraft_container::zip::Archive::read_with(bytes, &limits.container, &mut judge, work)?;
    Ok(diacraft_container::zip::copy_account_counted(&archive, work)?)
}

#[cfg(kani)]
#[path = "../../../kani-tests/crates/odg/src/lib/kani_proofs.rs"]
mod kani_proofs;

#[cfg(test)]
#[path = "../../../unit-tests/crates/odg/src/lib/fault.rs"]
mod fault;
