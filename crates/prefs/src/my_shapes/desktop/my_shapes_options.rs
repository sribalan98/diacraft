//! How to open My Shapes on the desktop.

use std::path::PathBuf;

use craft_settings::{Location, Probe};

/// How to open My Shapes on the desktop.
pub struct MyShapesOptions {
    /// Where the settings are (the same [`Location`] the profile was opened with).
    pub location: Location,
    /// What the folder rules look at. A test gives its own.
    pub probe: Probe,
    /// The platform's Documents folder: the program's is `dirs::document_dir()`, and a test names a folder of its own.
    pub documents: Option<PathBuf>,
}

impl MyShapesOptions {
    /// The options for `location`, the real environment and the real Documents folder.
    pub fn new(location: Location) -> MyShapesOptions {
        MyShapesOptions { location, probe: Probe::default(), documents: dirs::document_dir() }
    }

    /// What the folder rules look at.
    #[must_use]
    pub fn probe(mut self, probe: Probe) -> MyShapesOptions {
        self.probe = probe;
        self
    }

    /// The Documents folder, or none.
    #[must_use]
    pub fn documents(mut self, documents: Option<PathBuf>) -> MyShapesOptions {
        self.documents = documents;
        self
    }
}
