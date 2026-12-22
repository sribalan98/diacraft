//! What the host tests ask that needs nothing private to a host file: the catalog assets' codes, whether a stencil is waited for, and a clipboard of another system's making.

use diacraft_i18n::CATALOG_ASSETS;

use crate::app::DiacraftApp;
use crate::host::asset_host::Asset;
use crate::host::system_clipboard::Platform;

impl Asset {
    /// The code of the language a catalog is of.
    pub fn catalog_code(self) -> Option<&'static str> {
        match self {
            Asset::Catalog(at) => CATALOG_ASSETS.get(usize::from(at)).map(|(code, _)| *code),
            _ => None,
        }
    }
}

impl DiacraftApp {
    /// Whether a command waits for a stencil's file that has not come (for a test and `ui.inspect`).
    pub fn is_waiting_for_a_stencil(&self) -> bool {
        self.ui.stencil_files.is_waiting()
    }

    /// A window whose copies offer the formats of `platform`'s clipboard, in its order, and not this system's: a test of another system's item through a
    /// host of its own.
    pub fn with_copy_platform(mut self, platform: Platform) -> DiacraftApp {
        self.board.copy_platform = Some(platform);
        self
    }
}
