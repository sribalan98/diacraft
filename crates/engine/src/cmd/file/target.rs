//! What a save writes, by the name it is given.

use std::path::Path;

use diacraft_native::Kind as NativeKind;
use diacraft_vsdx::Variant;

use crate::file::{DrawioImage, EXCALIDRAW_SAVE_TYPE, drawio_extension};
use crate::nativefile;

use super::odg_variant_of_extension;

/// What a save writes, by the name it is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    /// `.diacraft`, `.diacraft-stencil` or `.diacraft-template`.
    Diacraft(NativeKind),
    /// One of the six VSDX types.
    Vsdx(Variant),
    /// An OpenDocument drawing (`.odg`) or drawing template (`.otg`), by the kind the name says.
    Odg(diacraft_odg::Variant),
    /// A draw.io file, `.drawio` or its other name `.dio`.
    Drawio,
    /// A draw.io file inside a picture, `.drawio.svg` or `.drawio.png` (W-R14).
    DrawioImage(DrawioImage),
    /// An Excalidraw scene, `.excalidraw`. (A scene inside a picture is an export only.)
    Excalidraw,
    /// A name that is no type of any of them.
    Other,
}

impl Target {
    /// The type a file's name names, in any case: [`Target::of`] its extension, and before that a name ending in `.drawio.svg` or `.drawio.png`, which is a diagram in a picture and
    /// not the picture its last extension names.
    pub(super) fn of_path(path: &Path) -> Target {
        match DrawioImage::of_path(path) {
            Some(image) => Target::DrawioImage(image),
            None => Target::of(path.extension().and_then(|e| e.to_str())),
        }
    }

    /// The type a file name's extension names, in any case (`drawio.svg` and `drawio.png` among them, as the lists of types name them).
    pub(super) fn of(extension: Option<&str>) -> Target {
        let Some(extension) = extension else { return Target::Other };
        if let Some(image) = DrawioImage::of_extension(extension) {
            Target::DrawioImage(image)
        } else if let Some(kind) = nativefile::kind_of_extension(extension) {
            Target::Diacraft(kind)
        } else if let Some(variant) = odg_variant_of_extension(extension) {
            Target::Odg(variant)
        } else if drawio_extension(extension).is_some() {
            Target::Drawio
        } else if extension.eq_ignore_ascii_case(EXCALIDRAW_SAVE_TYPE) {
            Target::Excalidraw
        } else {
            Variant::from_extension(extension).map_or(Target::Other, Target::Vsdx)
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/file/target/tests.rs"]
mod tests;
