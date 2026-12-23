//! What the person asks the check to skip and to flag.

/// What the person asks the check to skip and to flag.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Options {
    /// Words in capitals, of any length, are right.
    pub ignore_uppercase: bool,
    /// Words with a digit are right.
    pub ignore_numbers: bool,
    /// Web and mail addresses and file addresses are not read.
    pub ignore_internet: bool,
    /// A word written twice in a row is flagged.
    pub flag_repeated: bool,
    /// Custom dictionaries are not used. Ignore All still is.
    pub main_dictionary_only: bool,
    /// The grammar extra, off. Grammar is not built: no check reads this.
    pub grammar: bool,
}

impl Options {
    pub(super) fn for_engine(self) -> craft_proof::Options {
        #[expect(clippy::needless_update, reason = "craft-proof's options may gain a field, which keeps its default")]
        craft_proof::Options {
            ignore_uppercase: self.ignore_uppercase,
            ignore_uppercase_any_length: self.ignore_uppercase,
            ignore_numbers: self.ignore_numbers,
            ignore_internet: self.ignore_internet,
            ignore_file_addresses: self.ignore_internet,
            flag_repeated: self.flag_repeated,
            ..craft_proof::Options::default()
        }
    }
}

impl Default for Options {
    fn default() -> Options {
        Options {
            ignore_uppercase: true,
            ignore_numbers: true,
            ignore_internet: true,
            flag_repeated: true,
            main_dictionary_only: false,
            grammar: false,
        }
    }
}

impl From<&diacraft_prefs::ProofingPrefs> for Options {
    fn from(prefs: &diacraft_prefs::ProofingPrefs) -> Options {
        Options {
            ignore_uppercase: prefs.ignore_uppercase,
            ignore_numbers: prefs.ignore_numbers,
            ignore_internet: prefs.ignore_internet,
            flag_repeated: prefs.flag_repeated,
            main_dictionary_only: prefs.main_dictionary_only,
            grammar: prefs.grammar,
        }
    }
}
