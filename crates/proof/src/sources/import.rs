//! A dictionary added from a file: an `.aff`/`.dic` pair, or the pairs of an archive, a `.zip` or a LibreOffice extension.
//!
//! The archive is hostile input: it is read by the bounded ZIP reader, its entries and their sizes are capped, a name that would leave the folder is refused, and a
//! pair's name is held to plain file characters, since it becomes the name of a file in the person's folder. The licence files beside a pair come with it.

use std::collections::{BTreeMap, HashSet};

use diacraft_container::zip::Archive;
use diacraft_container::{ContainerError, Limits, Work};
use diacraft_doc::lang::{Tag, parse};
use thiserror::Error;

/// The most bytes of an archive.
pub const MAX_ARCHIVE_BYTES: usize = 128 << 20;
/// The most entries of an archive.
pub const MAX_ARCHIVE_ENTRIES: usize = 4096;
/// The most bytes of one `.aff` or `.dic` file.
pub const MAX_DICTIONARY_FILE: usize = craft_proof::MAX_FILE_BYTES;
/// The most pairs taken from one archive.
pub const MAX_IMPORT_PAIRS: usize = 64;
/// The most bytes the files read from one archive may take, once opened.
const MAX_OPENED_BYTES: u64 = 256 << 20;
/// The most characters of a pair's name.
const MAX_NAME_CHARS: usize = 100;
/// The most bytes of one licence file, and the most of them beside one pair.
const MAX_LICENCE_BYTES: usize = 1 << 20;
const MAX_LICENCES: usize = 16;

/// A pair ready to be written into the person's dictionaries folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pair {
    /// The file stem, such as `de_DE_frami`: the pair is `<name>.aff` and `<name>.dic`.
    pub name: String,
    /// The language the name says, if it says one.
    pub language: Option<Tag>,
    pub aff: Vec<u8>,
    pub dic: Vec<u8>,
    /// The licence files beside the pair, by file name.
    pub licences: Vec<(String, Vec<u8>)>,
}

/// Why a file was not added, in words for the person.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ImportError {
    #[error("the file is more than {MAX_ARCHIVE_BYTES} bytes")]
    TooBig,
    #[error("the archive cannot be read: {0}")]
    Archive(String),
    #[error("there is no pair of an .aff file and a .dic file of one name in it")]
    NoPair,
    #[error("there are more than {MAX_IMPORT_PAIRS} dictionaries in it")]
    TooManyPairs,
    #[error("`{0}` is not a name a dictionary file may have")]
    Name(String),
    #[error("`{0}` is more than {MAX_DICTIONARY_FILE} bytes")]
    FileTooBig(String),
    #[error("`{name}` cannot be read: {reason}")]
    Unreadable { name: String, reason: String },
}

/// The entries of an archive that are a pair's files, by folder and stem.
#[derive(Default)]
struct Found {
    aff: Option<usize>,
    dic: Option<usize>,
}

impl From<ContainerError> for ImportError {
    fn from(error: ContainerError) -> ImportError {
        ImportError::Archive(error.to_string())
    }
}

/// The language a dictionary's file name says: `de_DE_frami` is `de-DE`, `sr_Latn_RS` is `sr-Latn-RS`. `None` when it starts with no language.
pub fn language_of_stem(stem: &str) -> Option<Tag> {
    let mut parts = stem.split(['_', '-', '.', '@']);
    let language = parts.next().filter(|p| (2..=3).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_alphabetic()))?;
    let mut tag = language.to_owned();
    let mut next = parts.next();
    if let Some(script) = next.filter(|p| p.len() == 4 && p.bytes().all(|b| b.is_ascii_alphabetic())) {
        tag.push('-');
        tag.push_str(script);
        next = parts.next();
    }
    let region = |p: &&str| (p.len() == 2 && p.bytes().all(|b| b.is_ascii_alphabetic())) || (p.len() == 3 && p.bytes().all(|b| b.is_ascii_digit()));
    if let Some(region) = next.filter(region) {
        tag.push('-');
        tag.push_str(region);
    }
    parse(&tag).ok()
}

/// Whether `name` is a plain file stem: letters, digits, `_`, `-`, `.` and `@` of ASCII, not starting with a full stop.
fn plain_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_NAME_CHARS
        && !name.starts_with('.')
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b'@'))
}

/// A pair from the bytes of its two files, checked: the name is plain, each file is within its cap, the text decodes by the `.aff`'s `SET` line and holds words.
///
/// # Errors
///
/// [`ImportError`] says which of these failed.
pub fn pair(name: &str, aff: Vec<u8>, dic: Vec<u8>) -> Result<Pair, ImportError> {
    if !plain_name(name) {
        return Err(ImportError::Name(name.chars().take(64).collect()));
    }
    for (bytes, extension) in [(&aff, "aff"), (&dic, "dic")] {
        if bytes.len() > MAX_DICTIONARY_FILE {
            return Err(ImportError::FileTooBig(format!("{name}.{extension}")));
        }
    }
    let unreadable = |reason: String| ImportError::Unreadable { name: name.to_owned(), reason };
    let (_, words) = craft_proof::hunspell::decode(&aff, &dic).map_err(unreadable)?;
    if !holds_words(&words) {
        return Err(unreadable("the dictionary holds no words".to_owned()));
    }
    Ok(Pair { name: name.to_owned(), language: language_of_stem(name), aff, dic, licences: Vec::new() })
}

/// Whether a decoded `.dic` holds a word: a count of words and at least one line after it, or a line that is no count.
fn holds_words(dic: &str) -> bool {
    let mut lines = dic.lines().map(str::trim).filter(|line| !line.is_empty());
    match lines.next() {
        None => false,
        Some(first) if first.bytes().all(|b| b.is_ascii_digit()) => lines.next().is_some(),
        Some(_) => true,
    }
}

/// The folder and the file name of an entry's name.
fn split_name(name: &str) -> (&str, &str) {
    name.rsplit_once('/').unwrap_or(("", name))
}

fn is_licence(file: &str) -> bool {
    let start = |word: &str| file.get(..word.len()).is_some_and(|head| head.eq_ignore_ascii_case(word));
    ["readme", "copying", "license", "licence"].iter().any(|word| start(word))
}

/// The pairs an archive holds, with the licence files beside each, in the order of their names. Where two folders hold a pair of one name, the first is taken.
///
/// # Errors
///
/// [`ImportError`] when the bytes are no archive, past a cap, hold no pair or a pair that cannot be read.
pub fn import_archive(bytes: &[u8]) -> Result<Vec<Pair>, ImportError> {
    if bytes.len() > MAX_ARCHIVE_BYTES {
        return Err(ImportError::TooBig);
    }
    let limits = Limits {
        max_parts: MAX_ARCHIVE_ENTRIES,
        max_part_bytes: MAX_DICTIONARY_FILE as u64,
        max_package_bytes: MAX_OPENED_BYTES,
        ..Limits::default()
    };
    let mut archive = Archive::read(bytes, &limits)?;
    let mut pairs: BTreeMap<(String, String), Found> = BTreeMap::new();
    let mut licences: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (index, entry) in archive.entries().iter().enumerate().filter(|(_, e)| !e.folder) {
        let (folder, file) = split_name(&entry.name);
        if let Some(stem) = file.strip_suffix(".aff") {
            pairs.entry((folder.to_owned(), stem.to_owned())).or_default().aff = Some(index);
        } else if let Some(stem) = file.strip_suffix(".dic") {
            pairs.entry((folder.to_owned(), stem.to_owned())).or_default().dic = Some(index);
        } else if is_licence(file) {
            let beside = licences.entry(folder.to_owned()).or_default();
            if beside.len() < MAX_LICENCES {
                beside.push(index);
            }
        }
    }
    let mut names: HashSet<String> = HashSet::new();
    let mut taken = Vec::new();
    // The bytes handed out so far. The archive counts an entry once, but each pair of a folder takes its own copy of the folder's licences.
    let mut opened: u64 = 0;
    for ((folder, stem), found) in pairs {
        let (Some(aff), Some(dic)) = (found.aff, found.dic) else { continue };
        if !names.insert(stem.to_ascii_lowercase()) {
            continue;
        }
        if taken.len() >= MAX_IMPORT_PAIRS {
            return Err(ImportError::TooManyPairs);
        }
        let mut work = Work::default();
        let (aff, dic) = (archive.inflate(aff, &mut work)?, archive.inflate(dic, &mut work)?);
        charge(&mut opened, (aff.len() as u64).saturating_add(dic.len() as u64))?;
        let mut one = pair(&stem, aff, dic)?;
        one.licences = beside(&mut archive, licences.get(&folder), &mut opened)?;
        taken.push(one);
    }
    if taken.is_empty() {
        return Err(ImportError::NoPair);
    }
    Ok(taken)
}

/// Adds `bytes` to the bytes handed out, `opened`, unless that takes them past [`MAX_OPENED_BYTES`].
fn charge(opened: &mut u64, bytes: u64) -> Result<(), ImportError> {
    match opened.checked_add(bytes).filter(|total| *total <= MAX_OPENED_BYTES) {
        Some(total) => {
            *opened = total;
            Ok(())
        }
        None => Err(ContainerError::PackageTooLarge { limit: MAX_OPENED_BYTES }.into()),
    }
}

/// The licence files of one folder, by name, each charged to `opened` by the size its entry states before it is inflated (an inflate gives no more).
fn beside(archive: &mut Archive<'_>, indices: Option<&Vec<usize>>, opened: &mut u64) -> Result<Vec<(String, Vec<u8>)>, ImportError> {
    let mut out = Vec::new();
    for &index in indices.into_iter().flatten() {
        let Some(entry) = archive.entries().get(index) else { continue };
        let (_, file) = split_name(&entry.name);
        if !plain_name(file) || entry.size > MAX_LICENCE_BYTES as u64 {
            continue;
        }
        let file = file.to_owned();
        charge(opened, entry.size)?;
        out.push((file, archive.inflate(index, &mut Work::default())?));
    }
    Ok(out)
}
