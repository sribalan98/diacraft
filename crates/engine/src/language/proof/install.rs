//! The dictionaries a person adds, written into their folder and taken out of it.
//!
//! A pair is `<name>.aff` and `<name>.dic`, the name the one its language has in Hunspell (`de_DE`), so that craft-proof finds it first. The licence files beside it are
//! kept as `<name>.<file>`. Only a pair in the person's folder is ever removed. Where the folders automation may write are kept (`file_access`), each file written or
//! removed is judged by them, as the files of My Shapes are.

use std::path::{Path, PathBuf};

use diacraft_doc::lang::Tag;
use diacraft_proof::sources::{MAX_DICTIONARY_FILE, Pair, language_of_stem};

use crate::draw::Problem;
use crate::file_access::{self, Access};

/// The most entries of the folder a removal looks at.
const MOST_ENTRIES: usize = 4_096;

/// What was written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Installed {
    pub name: String,
    pub language: Option<Tag>,
}

/// The name Hunspell gives a language: `de-DE` is `de_DE`.
pub(crate) fn hunspell_name(tag: &Tag) -> String {
    tag.as_str().replace('-', "_")
}

fn cannot(what: &str, error: &std::io::Error) -> Problem {
    Problem::failed(format!("the dictionary could not be {what}: {error}"))
}

/// The path to write or remove `name` of `folder` at, refused in words where the folders automation may write do not reach it.
fn writable(folder: &Path, name: &str) -> Result<PathBuf, Problem> {
    file_access::allow_entry(&folder.join(name), Access::Write).map_err(|refusal| Problem::failed(refusal.words()))
}

/// The name each pair is kept under and the language it serves: the one `language` names for a single pair, else the one the pair's own name says.
pub(crate) fn named<'a>(pairs: &'a [Pair], language: Option<&Tag>) -> Result<Vec<(String, Tag, &'a Pair)>, Problem> {
    let mut named = Vec::with_capacity(pairs.len());
    for pair in pairs {
        let (name, tag) = match (language, &pair.language) {
            (Some(given), _) if pairs.len() == 1 => (hunspell_name(given), given.clone()),
            (_, Some(own)) => (pair.name.clone(), own.clone()),
            _ => {
                return Err(Problem::bad(format!(
                    "`{}` does not say its language: give `language`, with one pair at a time",
                    crate::error::shown(&pair.name)
                )));
            }
        };
        if pair.aff.len() > MAX_DICTIONARY_FILE || pair.dic.len() > MAX_DICTIONARY_FILE {
            return Err(Problem::failed("the dictionary is too big"));
        }
        named.push((name, tag, pair));
    }
    Ok(named)
}

/// Writes each pair into `folder`, naming one whose name says no language after `language`. A pair of a name that is there is replaced.
pub(crate) fn install(folder: &Path, pairs: &[Pair], language: Option<&Tag>) -> Result<Vec<Installed>, Problem> {
    let named = named(pairs, language)?;
    // Every file is judged before any folder is made or file written.
    let mut files: Vec<(PathBuf, &[u8])> = Vec::new();
    for (name, _, pair) in &named {
        // The `.aff` first: craft-proof reads a pair by its `.dic`, so a half-written pair is not one.
        files.push((writable(folder, &format!("{name}.aff"))?, pair.aff.as_slice()));
        files.push((writable(folder, &format!("{name}.dic"))?, pair.dic.as_slice()));
        for (file, bytes) in &pair.licences {
            files.push((writable(folder, &format!("{name}.{file}"))?, bytes.as_slice()));
        }
    }
    std::fs::create_dir_all(folder).map_err(|e| cannot("written", &e))?;
    for (path, bytes) in files {
        diacraft_prefs::written(craft_atomic::atomic_write(&path, bytes)).map_err(|e| cannot("written", &e))?;
    }
    let done = named.into_iter().map(|(name, language, _)| Installed { name, language: Some(language) }).collect();
    Ok(done)
}

/// Removes the pairs of `folder` whose name says `tag`, with their licence files. How many pairs went.
pub(crate) fn remove_pair(folder: &Path, tag: &Tag) -> Result<usize, Problem> {
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(e) => return Err(cannot("removed", &e)),
    };
    let names: Vec<String> = entries.take(MOST_ENTRIES).filter_map(|entry| entry.ok()?.file_name().into_string().ok()).collect();
    let stems: Vec<&str> =
        names.iter().filter_map(|name| name.strip_suffix(".dic")).filter(|stem| language_of_stem(stem).as_ref() == Some(tag)).collect();
    for stem in &stems {
        for name in &names {
            let of_pair = name.strip_prefix(stem).is_some_and(|rest| rest.starts_with('.'));
            if of_pair {
                std::fs::remove_file(writable(folder, name)?).map_err(|e| cannot("removed", &e))?;
            }
        }
    }
    Ok(stems.len())
}
