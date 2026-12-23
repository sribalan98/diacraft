//! Settings built from snap words, for the tests.

use diacraft_doc::SnapWords;

use super::SnapSettings;

impl SnapSettings {
    /// The settings these words say: the defaults, but for the options of every word that is a number (or, for `DynamicGridEnabled`, a boolean).
    pub fn from_words(words: &SnapWords) -> SnapSettings {
        let mut settings = SnapSettings::default();
        settings.read_words(words);
        settings
    }
}
