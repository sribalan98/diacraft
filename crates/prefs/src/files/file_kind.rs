//! The two kinds of file the settings keep beside `config.toml`.

/// The two kinds of file the settings keep beside `config.toml`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FileKind {
    /// A custom dictionary: a word to a line (`words.rs`).
    Dictionary,
    /// An AutoCorrect replacement list for a language: `typed<TAB>replacement` rows.
    AutoCorrect,
}

impl FileKind {
    /// Both kinds.
    pub const ALL: [FileKind; 2] = [FileKind::Dictionary, FileKind::AutoCorrect];

    /// The folder of `proofing/` the kind lives in.
    pub const fn folder(self) -> &'static str {
        match self {
            FileKind::Dictionary => "dictionaries",
            FileKind::AutoCorrect => "autocorrect",
        }
    }

    /// What a file of the kind is called in a sentence.
    pub const fn what(self) -> &'static str {
        match self {
            FileKind::Dictionary => "dictionary",
            FileKind::AutoCorrect => "AutoCorrect list",
        }
    }

    /// The extension a file of the kind has, in lower case.
    pub const fn extension(self) -> &'static str {
        match self {
            FileKind::Dictionary => "dic",
            FileKind::AutoCorrect => "tsv",
        }
    }

    /// The most bytes of a file of the kind (1 MB a dictionary, 1 MiB an AutoCorrect list).
    pub const fn max_bytes(self) -> usize {
        match self {
            FileKind::Dictionary => crate::words::MAX_DICT_FILE_BYTES,
            FileKind::AutoCorrect => 1 << 20,
        }
    }

    /// The kind whose folder is `folder`.
    pub fn of_folder(folder: &str) -> Option<FileKind> {
        FileKind::ALL.into_iter().find(|kind| kind.folder() == folder)
    }
}
