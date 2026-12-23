//! The writer a save used: one variant for each way a file is made (`file.check_compatibility`'s `writer`).

/// The writer a save used: one variant for each way a file is made (`file.check_compatibility`'s `writer`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Writer {
    /// DiaCraft's own format, written from the model (`save_native`).
    Diacraft,
    /// The VSDX writer, with no file to splice into: the file is written from the drawing alone.
    VsdxModel,
    /// The VSDX writer, splicing the edit into the bytes of the file the drawing was opened from.
    VsdxSplice,
    /// The `.odg` writer, with no package to splice into: the file is written from the drawing alone.
    OdgModel,
    /// The `.odg` writer, splicing the edit into the package the drawing was opened from.
    OdgSplice,
    /// The draw.io writer, from the model: every page, with a summary of what the file cannot hold.
    DrawioModel,
    /// The scene writer, from the model: one page, with a summary of what the file cannot hold.
    ExcalidrawModel,
}

impl Writer {
    /// The word the answer of `file.check_compatibility` says: `diacraft`, `vsdx_model`, `vsdx_splice`, `odg_model`, `odg_splice`, `drawio_model` or `excalidraw_model`.
    pub(crate) const fn word(self) -> &'static str {
        match self {
            Writer::Diacraft => "diacraft",
            Writer::VsdxModel => "vsdx_model",
            Writer::VsdxSplice => "vsdx_splice",
            Writer::OdgModel => "odg_model",
            Writer::OdgSplice => "odg_splice",
            Writer::DrawioModel => "drawio_model",
            Writer::ExcalidrawModel => "excalidraw_model",
        }
    }
}
