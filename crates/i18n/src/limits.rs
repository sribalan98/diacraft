//! The numbers that bound what a catalog, a language tag and a list of preferred languages may be, and the share a language is offered at.
//!
//! A text past a number here is refused or cut, and the log says so. The numbers are the same for the catalogs built in, a contributor's folder and the catalogs the browser
//! fetches.

/// The most bytes of one catalog file. A file past it is not used.
pub const MAX_CATALOG_BYTES: usize = 2 << 20;

/// The most rows of one catalog. The rows after them are left out.
pub const MAX_ROWS: usize = 20_000;

/// The most bytes of one row. A row past it is left out.
pub const MAX_ROW_BYTES: usize = 16 << 10;

/// The most locales a contributor's folder is read for. The rest of its folders are left out.
pub const MAX_LOCALES: usize = 64;

/// The most bytes of a language tag, as BCP 47 advises. A tag past it names no language.
pub const MAX_TAG_BYTES: usize = 35;

/// The most preferred languages of the system that are looked at. The rest are left out.
pub const MAX_PREFERRED: usize = 16;

/// The languages that may be offered below the offered share, the seven of the first translation: what is translated in them is the ribbon and the Language page, so a
/// person who chooses one sees much of the window in English, and the page says so, in words, under the list. Take a language out of this list when its catalog reaches
/// the share; the list is empty when every offered language has.
pub const OFFERED_BELOW_THE_SHARE: &[&str] = &["da", "de", "es", "fr", "it", "pt-br", "sv"];
