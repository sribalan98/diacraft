//! One page as an Excalidraw scene: alone, or inside the picture of the page.

use super::EXCALIDRAW_SAVE_TYPE;
use std::path::Path;

/// One page as an Excalidraw scene: alone, or inside the picture of the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExcalidrawExport {
    Scene,
    Png,
    Svg,
}

impl ExcalidrawExport {
    /// All, in the order lists name them.
    pub const ALL: [Self; 3] = [Self::Scene, Self::Png, Self::Svg];

    /// The extension of its files, without the first dot.
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Scene => EXCALIDRAW_SAVE_TYPE,
            Self::Svg => "excalidraw.svg",
            Self::Png => "excalidraw.png",
        }
    }

    /// What a list of file types calls it.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Scene => "Excalidraw scene (.excalidraw)",
            Self::Png => "Excalidraw picture with scene (PNG)",
            Self::Svg => "Excalidraw picture with scene (SVG)",
        }
    }

    /// The form a file at `path` is named for, in any case.
    pub fn of_path(path: &Path) -> Option<Self> {
        let name = path.file_name()?.to_str()?.to_ascii_lowercase();
        Self::ALL.into_iter().find(|format| name.strip_suffix(format.extension()).is_some_and(|stem| stem.ends_with('.')))
    }
}
