//! The five generated files, as text.

/// The five generated files, as text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Files {
    /// LCID numbers and language tags, from ICU's `locmap.cpp`.
    pub lcid: String,
    /// The English names of languages, scripts and regions, from CLDR's `cldr-localenames-full`.
    pub names: String,
    /// Each language's quotation marks, from CLDR's `cldr-misc-full`.
    pub quotes: String,
    /// Each language's likely script, from CLDR's `likelySubtags.json`.
    pub scripts: String,
    /// The day each region's week begins on, from CLDR's `weekData.json`.
    pub weekdays: String,
}

impl Files {
    /// The files with their names, in the order they are written and reported.
    pub fn named(&self) -> [(&'static str, &str); 5] {
        [
            ("lcid.rs", &self.lcid),
            ("names.rs", &self.names),
            ("quotes.rs", &self.quotes),
            ("scripts.rs", &self.scripts),
            ("weekdays.rs", &self.weekdays),
        ]
    }
}
