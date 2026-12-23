//! What the proof crate's tests read that the program does not: why a dictionary found for a language could not be read.

use craft_proof::ProofLang;
use diacraft_doc::lang::Tag;

use crate::Sources;

impl Sources {
    /// Why the dictionary found for `tag` could not be read, also where another source served the language instead.
    pub fn load_error(&self, tag: &Tag) -> Option<String> {
        craft_proof::dictionary_load_error(ProofLang::from_tag(Some(tag.as_str())))
    }
}
