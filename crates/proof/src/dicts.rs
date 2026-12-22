//! Custom dictionaries and the Ignore All list.
//!
//! A custom dictionary is a word list of the person and the languages it serves. Its file format, its caps and its list of entries are the settings store's
//! (`diacraft_prefs`), so that the store writes what the checker reads. Words are matched by their lower-case, composed (NFC) form, as craft-proof matches its own.
//! Ignore All is a list for the open drawing alone: it is not a file, and it serves every language.

mod custom_dictionaries;
mod ignore_list;

pub use custom_dictionaries::{CustomDictionaries, serves};
/// A custom dictionary as the settings list it: its name, its file, the language it serves (`all` or a tag) and whether Add writes to it.
pub use diacraft_prefs::DictionaryEntry as Dictionary;
/// The most custom dictionaries a person has.
pub use diacraft_prefs::MAX_DICTIONARIES;
/// Why a word list or a word is refused, in words for the person.
pub use diacraft_prefs::words::WordError as DictError;
/// A word list read: its lines, its words and the lines it skipped.
pub use diacraft_prefs::words::WordFile as WordList;
/// `text` if it is one word: at most 64 characters, no space, control character or invisible mark, and no `#` at its start.
pub use diacraft_prefs::words::check_word;
/// The most bytes of a word list and the most words of one.
pub use diacraft_prefs::words::{MAX_DICT_FILE_BYTES as MAX_DICT_FILE, MAX_WORDS as MAX_DICT_WORDS};
pub use ignore_list::IgnoreList;

use icu_normalizer::ComposingNormalizerBorrowed;

/// Reads a word list: UTF-8 or UTF-16 with a byte order mark, one word a line, `#` a comment.
///
/// # Errors
///
/// [`DictError`] when the bytes are past a cap or are not text.
pub fn read(bytes: &[u8]) -> Result<WordList, DictError> {
    diacraft_prefs::words::read(bytes)
}

/// The list as UTF-8 text, one line each, as the settings store writes it.
pub fn write(list: &WordList) -> Vec<u8> {
    list.render()
}

/// The form a word is matched by: lower case, then composed (NFC).
pub fn word_key(word: &str) -> String {
    let lower = word.to_lowercase();
    ComposingNormalizerBorrowed::new_nfc().normalize(&lower).into_owned()
}
