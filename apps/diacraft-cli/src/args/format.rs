//! The file formats `export` writes, by the extension of `--out`.

use diacraft_engine::file::ExcalidrawExport;

/// The file formats `export` writes, by the extension of `--out`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Png,
    Svg,
    Pdf,
    /// A presentation: a slide for each page of the drawing, or for the one `--page` names.
    Pptx,
    /// A web page: every page of the drawing (or the one `--page` names) as inline SVG in one file. `convert` does not write it.
    Html,
    /// One page as an Excalidraw scene, alone or inside its picture.
    Excalidraw(ExcalidrawExport),
}

impl Format {
    /// The format an output path's extension names, in any case; `None` for any other.
    pub fn of(path: &str) -> Option<Format> {
        if let Some(scene) = ExcalidrawExport::of_path(std::path::Path::new(path)) {
            return Some(Format::Excalidraw(scene));
        }
        let extension = std::path::Path::new(path).extension()?.to_str()?;
        match extension.to_ascii_lowercase().as_str() {
            "png" => Some(Format::Png),
            "svg" => Some(Format::Svg),
            "pdf" => Some(Format::Pdf),
            "html" | "htm" => Some(Format::Html),
            "pptx" => Some(Format::Pptx),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Format::Png => "png",
            Format::Svg => "svg",
            Format::Pdf => "pdf",
            Format::Html => "html",
            Format::Pptx => "pptx",
            Format::Excalidraw(scene) => scene.extension(),
        }
    }
}
