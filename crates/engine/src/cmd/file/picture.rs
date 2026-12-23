//! What a person may name to export to.

use std::path::Path;

use crate::file::DrawioImage;

/// The words of a name that is no export type: the file must end in one of the types a page may be exported to.
pub(super) const EXPORT_WORDS: &str = "the file name must end in .png, .svg, .pdf, .html, .pptx, .drawio or .excalidraw";

/// What a person may name to export to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Picture {
    Png,
    Svg,
    Pdf,
}

impl Picture {
    /// The picture a diagram is inside.
    pub(super) fn holding(image: DrawioImage) -> Picture {
        match image {
            DrawioImage::Svg => Picture::Svg,
            DrawioImage::Png => Picture::Png,
        }
    }

    pub(super) fn of(path: &Path) -> Option<Picture> {
        match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
            "png" => Some(Picture::Png),
            "svg" => Some(Picture::Svg),
            "pdf" => Some(Picture::Pdf),
            _ => None,
        }
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Picture::Png => "png",
            Picture::Svg => "svg",
            Picture::Pdf => "pdf",
        }
    }
}
