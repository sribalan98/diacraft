//! A draw.io diagram inside a picture (W-R14): a `.drawio.svg` or a `.drawio.png`.

use std::path::Path;

/// A draw.io diagram inside a picture (W-R14): a `.drawio.svg` or a `.drawio.png`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawioImage {
    /// An SVG whose root holds the whole file in `content`.
    Svg,
    /// A PNG that holds the whole file in a text chunk.
    Png,
}

impl DrawioImage {
    /// Both, in the order lists name them.
    pub const ALL: [DrawioImage; 2] = [DrawioImage::Svg, DrawioImage::Png];

    /// The extension of its files, without the first dot: `drawio.svg` or `drawio.png`.
    pub const fn extension(self) -> &'static str {
        match self {
            DrawioImage::Svg => "drawio.svg",
            DrawioImage::Png => "drawio.png",
        }
    }

    /// The word `file.status` says as its variant: `drawio_svg` or `drawio_png`.
    pub const fn variant(self) -> &'static str {
        match self {
            DrawioImage::Svg => "drawio_svg",
            DrawioImage::Png => "drawio_png",
        }
    }

    /// The image whose [`extension`](DrawioImage::extension) `extension` is, in any case.
    pub fn of_extension(extension: &str) -> Option<DrawioImage> {
        DrawioImage::ALL.into_iter().find(|image| image.extension().eq_ignore_ascii_case(extension))
    }

    /// The image a file at `path` is named for, in any case: its name ends in `.drawio.svg` or `.drawio.png` (W-R14). A plain `.svg` or `.png` is none.
    pub fn of_path(path: &Path) -> Option<DrawioImage> {
        let name = path.file_name()?.to_string_lossy().to_ascii_lowercase();
        DrawioImage::ALL.into_iter().find(|image| name.strip_suffix(image.extension()).is_some_and(|stem| stem.ends_with('.')))
    }
}
