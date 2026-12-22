//! The kinds of file the Save dialog offers: which, and in what order.
//!
//! **Which is the engine's to say.** The window keeps no table of the saves across formats that are written: for each kind it might offer
//! it asks [`diacraft_engine::Session::save_as_allows`], the save-path table asked without saving, and offers what it allows, so a writer
//! wired later adds its kind with no change here. **The order is the window's** ([`save_kinds`]): the drawing's own type first, the one the
//! dialog selects, then `STENCIL_KINDS` or `DRAWING_KINDS`.
//! A kind is a label and an extension, which for a diagram inside a picture has two parts (`drawio.svg`):
//! [`extension_of`] reads the type a name is called by. `.fodg` is never a kind, as no Save As writes one; `.otg`, the
//! OpenDocument drawing template the engine writes beside the `.odg` (`odgfile::SAVE_TYPES`), is listed after it.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use diacraft_engine::file::ExcalidrawExport;

/// The extension of a draw.io diagram as the dialogs write it.
pub(crate) const DRAWIO_EXTENSION: &str = "drawio";

/// The extensions of a diagram inside an SVG and inside a PNG, as the dialogs write them.
pub(crate) const DRAWIO_SVG: &str = "drawio.svg";
pub(crate) const DRAWIO_PNG: &str = "drawio.png";

/// The extension of an Excalidraw scene as the dialogs write it. (A scene inside a picture is an export only: [`ExcalidrawExport`].)
pub(crate) const EXCALIDRAW_EXTENSION: &str = ExcalidrawExport::Scene.extension();

/// Every kind a Save dialog may offer, with its label. The order of the list is the order the kinds follow the drawing's own (see [`save_kinds`]). The six VSDX types are
/// named by their file-type labels, with the product's name (`cargo xtask brands` lets these exact labels through, and the name
/// nowhere else in this file); DiaCraft's own types and the OpenDocument ones keep their names.
const KINDS: [SaveKind; 15] = [
    SaveKind { label: "DiaCraft drawing (.diacraft)", extension: "diacraft" },
    SaveKind { label: "DiaCraft stencil (.diacraft-stencil)", extension: "diacraft-stencil" },
    SaveKind { label: "DiaCraft template (.diacraft-template)", extension: "diacraft-template" },
    SaveKind { label: "OpenDocument drawing (.odg)", extension: "odg" },
    SaveKind { label: "OpenDocument drawing template (.otg)", extension: "otg" },
    SaveKind { label: "draw.io diagram (.drawio)", extension: DRAWIO_EXTENSION },
    SaveKind { label: "draw.io diagram in an SVG image (.drawio.svg)", extension: DRAWIO_SVG },
    SaveKind { label: "draw.io diagram in a PNG image (.drawio.png)", extension: DRAWIO_PNG },
    SaveKind { label: ExcalidrawExport::Scene.label(), extension: EXCALIDRAW_EXTENSION },
    SaveKind { label: "Visio Drawing (.vsdx)", extension: "vsdx" },
    SaveKind { label: "Visio Macro-Enabled Drawing (.vsdm)", extension: "vsdm" },
    SaveKind { label: "Visio Stencil (.vssx)", extension: "vssx" },
    SaveKind { label: "Visio Macro-Enabled Stencil (.vssm)", extension: "vssm" },
    SaveKind { label: "Visio Template (.vstx)", extension: "vstx" },
    SaveKind { label: "Visio Macro-Enabled Template (.vstm)", extension: "vstm" },
];

/// What follows a stencil's own type.
const STENCIL_KINDS: [&str; 3] = ["diacraft-stencil", "vssx", "vssm"];

/// What follows another drawing's own type: DiaCraft's drawing and template, the OpenDocument drawing and its template, the draw.io diagram and the diagram inside a picture, the
/// Excalidraw scene, and the six VSDX types.
const DRAWING_KINDS: [&str; 14] = [
    "diacraft",
    "diacraft-template",
    "odg",
    "otg",
    DRAWIO_EXTENSION,
    DRAWIO_SVG,
    DRAWIO_PNG,
    EXCALIDRAW_EXTENSION,
    "vsdx",
    "vsdm",
    "vssx",
    "vssm",
    "vstx",
    "vstm",
];

/// One kind of file the Save dialog offers: the label it shows, and the extension (without the dot, in lower case) a file of the kind is called by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SaveKind {
    pub label: &'static str,
    pub extension: &'static str,
}

/// What the Save dialog is asked: the name to start with, and the kinds of file to offer, the first of them the one the dialog selects, and the folder it starts in when
/// the window knows one: the folder a draw.io diagram came from, for the drawing made of it that has no file yet. `None` is where the dialog starts for any drawing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SaveRequest {
    pub name: String,
    pub kinds: Vec<SaveKind>,
    pub directory: Option<PathBuf>,
}

/// What chooses the file to save to: the desktop app's native Save dialog. It is given what to ask ([`SaveRequest`]), blocks until the person chooses or cancels, and answers the
/// path or `None`.
pub type SavePicker = Arc<dyn Fn(SaveRequest) -> Option<PathBuf> + Send + Sync>;

/// Whether `extension` (no dot, any case) names a draw.io diagram: `.drawio`, or `.dio`, which the engine takes as the same type.
pub(crate) fn is_drawio(extension: &str) -> bool {
    extension.eq_ignore_ascii_case(DRAWIO_EXTENSION) || extension.eq_ignore_ascii_case("dio")
}

/// Whether `extension` (no dot, any case) names a diagram inside a picture.
pub(crate) fn is_diagram_image(extension: &str) -> bool {
    extension.eq_ignore_ascii_case(DRAWIO_SVG) || extension.eq_ignore_ascii_case(DRAWIO_PNG)
}

/// The type the name (or path) `name` is called by, without the dot: `drawio.svg`, `drawio.png`, `excalidraw.svg` or `excalidraw.png` when it ends in one (in any case), as the engine reads
/// it, else what follows its last dot.
pub(crate) fn extension_of(name: &str) -> Option<&str> {
    let image = [DRAWIO_SVG, DRAWIO_PNG, ExcalidrawExport::Svg.extension(), ExcalidrawExport::Png.extension()].into_iter().find_map(|image| {
        let at = name.len().checked_sub(image.len())?;
        let end = name.get(at..)?;
        (end.eq_ignore_ascii_case(image) && name.get(..at)?.ends_with('.')).then_some(end)
    });
    image.or_else(|| Path::new(name).extension().and_then(|e| e.to_str()))
}

/// `name` without the type [`extension_of`] reads in it and its dot; a name with none is itself.
pub(crate) fn stem_of(name: &str) -> &str {
    extension_of(name).and_then(|e| name.get(..name.len().checked_sub(e.len() + 1)?)).unwrap_or(name)
}

/// Whether a name that ends in `typed` is of the kind whose extension is `extension`: the same in any case, or the other name of a diagram.
pub(crate) fn names_kind(extension: &str, typed: &str) -> bool {
    extension.eq_ignore_ascii_case(typed) || (extension == DRAWIO_EXTENSION && is_drawio(typed))
}

/// The kind whose extension is `extension` (in any case), if it is one the dialog offers.
pub fn kind_of(extension: &str) -> Option<SaveKind> {
    KINDS.into_iter().find(|kind| kind.extension.eq_ignore_ascii_case(extension))
}

/// The macro-enabled type of a VSDX type that holds no macro project (`vsdx` is `vsdm`, `vssx` `vssm`, `vstx` `vstm`, in any case), or `None` for any other. A save of a drawing that holds a
/// macro project to the type that cannot hold it is refused by the engine (`EngineError::MacrosNotAllowed`), and the window offers the twin as a way out (`ask.rs`): the names are those of
/// the VSDX file types the engine's own words name (".vsdm, .vssm or .vstm"). **A draw.io diagram and an Excalidraw scene hold no project either** (the window offers the way out it
/// offers for `.vsdx`), so their twin is the macro-enabled drawing.
pub(crate) fn macro_twin(extension: &str) -> Option<&'static str> {
    match extension.to_ascii_lowercase().as_str() {
        "vsdx" | "drawio" | "dio" | DRAWIO_SVG | DRAWIO_PNG | EXCALIDRAW_EXTENSION => Some("vsdm"),
        "vssx" => Some("vssm"),
        "vstx" => Some("vstm"),
        _ => None,
    }
}

/// The kinds to offer for a drawing whose own type is `own` (an extension), and which is a stencil or not: `own` first, then the kinds that follow it, **each only if `allows`** says
/// the engine writes it for this drawing. No kind twice.
pub fn save_kinds(own: &str, stencil: bool, allows: impl Fn(&str) -> bool) -> Vec<SaveKind> {
    let rest: &[&str] = if stencil { &STENCIL_KINDS } else { &DRAWING_KINDS };
    let mut kinds: Vec<SaveKind> = Vec::new();
    // A drawing that is a diagram inside a picture offers the diagram type second.
    let second = is_diagram_image(own).then_some(DRAWIO_EXTENSION);
    for extension in std::iter::once(own).chain(second).chain(rest.iter().copied()) {
        if let Some(kind) = kind_of(extension)
            && allows(kind.extension)
            && !kinds.contains(&kind)
        {
            kinds.push(kind);
        }
    }
    kinds
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/files/save_kinds/tests.rs"]
mod tests;
