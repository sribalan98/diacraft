//! The format of a drawing's working file: what a save of the drawing writes unless the person picks another, and what decides which of the two save paths (`cmd/file.rs`, `save_path`) a save takes.

/// The format of a drawing's working file: what a save of the drawing writes unless the person picks another, and what decides which of the two save paths
/// (`cmd/file.rs`, `save_path`) a save takes. `.diacraft` is DiaCraft's own, and the others are the formats it writes beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FileFormat {
    /// DiaCraft's own format, `.diacraft`, `.diacraft-stencil` and `.diacraft-template`.
    Diacraft,
    /// A VSDX package: the six VSDX types.
    Vsdx,
    /// An OpenDocument drawing, `.odg` or `.fodg`.
    Odg,
    /// A draw.io file, `.drawio` or `.dio`: one that a Save As made the drawing's own. The session keeps none of its bytes, and every save writes it whole from the model.
    Drawio,
    /// An Excalidraw scene, `.excalidraw`: one that a Save As made the drawing's own. It holds one page ([`SceneState`](crate::io::disk::file::SceneState)), the session keeps none of its bytes, and every save writes it whole
    /// from the model.
    Excalidraw,
}

impl FileFormat {
    /// The word `file.status` says: `diacraft`, `vsdx`, `odg`, `drawio` or `excalidraw`.
    pub const fn word(self) -> &'static str {
        match self {
            FileFormat::Diacraft => "diacraft",
            FileFormat::Vsdx => "vsdx",
            FileFormat::Odg => "odg",
            FileFormat::Drawio => "drawio",
            FileFormat::Excalidraw => "excalidraw",
        }
    }
}
