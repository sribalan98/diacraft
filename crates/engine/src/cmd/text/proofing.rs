//! The proofing options and the dictionaries the checker reads, as commands: `proofing.options`, `language.dictionaries`,
//! `language.add_dictionary` and `language.remove_dictionary`. They are the person's settings; nothing is written into a drawing.

use std::path::{Path, PathBuf};

use diacraft_doc::lang::{self, Tag};
use diacraft_proof::sources::{ImportError, MAX_ARCHIVE_BYTES, MAX_DICTIONARY_FILE, Pair, import_archive, pair};
use diacraft_proof::{Source, State};
use serde_json::{Value, json};

use crate::Session;
use crate::cmd::dictionary::saved;
use crate::cmd::params::optional_bool;
use crate::cmd::{CommandSpec, always, optional_text, refuse_in_group, required_text};
use crate::error::{Result, bad, failed};
use crate::file::read_file;
use crate::proof::{Proofing, install, remove_pair};

/// The options a command sets, in the order the answer lists them.
const OPTIONS: [&str; 7] =
    ["check_as_you_type", "hide_errors", "ignore_uppercase", "ignore_numbers", "ignore_internet", "flag_repeated", "main_dictionary_only"];

/// What a call names to add: the two files of one pair, or an archive.
enum Given<'a> {
    Pair(&'a str, &'a str),
    Archive(&'a str),
}

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "proofing.options",
            "Proofing Options",
            ["Review", "Proofing"],
            None,
            "check_as_you_type: boolean, optional, marks while text is edited; hide_errors: boolean, optional, hide the marks; \
             ignore_uppercase: boolean, optional, words in capitals are right; ignore_numbers: boolean, optional. Words with numbers are right; \
             ignore_internet: boolean, optional, web, mail and file addresses are not read; flag_repeated: boolean, optional, flag a word written twice in a row; \
             main_dictionary_only: boolean, optional, custom dictionaries are not used",
            always,
            options_command
        ),
        cmd!(query "language.dictionaries", "Show Proofing Dictionaries", ["Review", "Language"], None, "none", always, dictionaries_command),
        cmd!(
            "language.add_dictionary",
            "Add Proofing Dictionary",
            ["Review", "Language"],
            None,
            "aff: text, optional, the path of a Hunspell .aff file, with dic; dic: text, optional, the path of its .dic file; \
             file: text, optional. The path of a zip archive or LibreOffice extension (.oxt) holding pairs, instead of aff and dic; \
             language: text, optional, the language a single pair is for, when its name says none or another",
            always,
            add_command
        ),
        cmd!(
            "language.remove_dictionary",
            "Remove Proofing Dictionary",
            ["Review", "Language"],
            None,
            "language: text, the language whose added dictionary is removed, never a system or shipped one",
            always,
            remove_command
        ),
    ]
}

fn options_json(s: &mut Session) -> Value {
    let o = s.proofing_mut().options();
    json!({
        "check_as_you_type": o.check_as_you_type,
        "hide_errors": o.hide_errors,
        "ignore_uppercase": o.ignore_uppercase,
        "ignore_numbers": o.ignore_numbers,
        "ignore_internet": o.ignore_internet,
        "flag_repeated": o.flag_repeated,
        "main_dictionary_only": o.main_dictionary_only,
    })
}

fn options_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "proofing.options";
    refuse_in_group(s, ID)?;
    let mut wanted = [None; OPTIONS.len()];
    for (slot, key) in wanted.iter_mut().zip(OPTIONS) {
        *slot = optional_bool(p, key, ID)?;
    }
    let before = options_json(s);
    let done = s.proofing_mut().set_options(|o| {
        let targets = [
            &mut o.check_as_you_type,
            &mut o.hide_errors,
            &mut o.ignore_uppercase,
            &mut o.ignore_numbers,
            &mut o.ignore_internet,
            &mut o.flag_repeated,
            &mut o.main_dictionary_only,
        ];
        for (target, value) in targets.into_iter().zip(wanted) {
            if let Some(value) = value {
                *target = value;
            }
        }
    });
    let mut answer = options_json(s);
    let changed: Vec<&str> = OPTIONS.iter().filter(|key| before.get(**key) != answer.get(**key)).copied().collect();
    answer["changed"] = json!(changed);
    Ok(saved(answer, done.unsaved))
}

fn source_json(source: &Source) -> (&'static str, Option<String>) {
    let file = source.file().map(|f| f.display().to_string());
    // A pair the program gives, its own word list and its embedded dictionary are all built in to a person.
    let name = match source {
        Source::Registered | Source::Embedded | Source::WordList => "built-in",
        Source::Person(_) => "added",
        Source::Shipped(_) => "shipped",
        Source::System(_) => "system",
    };
    (name, file)
}

/// [`source_json`] for the dictionary of `language`: a pair given to the checker as bytes is the person's when they added it in this visit.
fn source_of(proofing: &Proofing, language: &str, source: &Source) -> (&'static str, Option<String>) {
    let (name, file) = source_json(source);
    let added = matches!(source, Source::Registered) && lang::parse(language).is_ok_and(|tag| proofing.is_added_for_the_visit(&tag));
    (if added { "added" } else { name }, file)
}

fn state_json(state: &State) -> (&'static str, Option<String>) {
    match state {
        State::Ready(_) => ("ready", None),
        State::Loading => ("loading", None),
        State::Missing(name) => ("missing", Some(format!("look for {name}"))),
        State::Unreadable(reason) => ("unreadable", Some(reason.clone())),
    }
}

/// The dictionaries found without reading one, for [`proofing_of`].
pub(in crate::cmd) fn found_dictionaries(s: &mut Session) -> Vec<(String, Source)> {
    s.proofing_mut().sources().available()
}

/// What `language.list` says of a language's dictionary: `proofing`, and `source` when it is ready. The dictionary is read when `read` is asked; else what is known without
/// reading tells it, and a language with no dictionary among `found` is missing. `None` for no language.
pub(in crate::cmd) fn proofing_of(
    s: &mut Session,
    tag: &Tag,
    read: bool,
    found: &[(String, Source)],
) -> Option<(&'static str, Option<&'static str>)> {
    if lang::is_no_language(tag.as_str()) {
        return None;
    }
    let proofing = s.proofing_mut();
    let state = if read { Some(proofing.dictionary_of(tag)) } else { proofing.sources().state(tag) };
    let proofing = &*proofing;
    let words = |source: &Source| source_of(proofing, tag.as_str(), source).0;
    Some(match state {
        Some(State::Ready(source)) => ("ready", Some(words(&source))),
        Some(state) => (state_json(&state).0, None),
        None => proofing.sources().known_among(tag, found).map_or(("missing", None), |source| ("ready", Some(words(&source)))),
    })
}

fn dictionaries_command(s: &mut Session, _: &Value) -> Result<Value> {
    let counts = s.proofing_counts();
    let proofing: &Proofing = s.proofing_mut();
    let sources = proofing.sources();
    let (person, shipped) = sources.folders();
    let show = |folder: &Option<PathBuf>| folder.as_ref().map(|f| f.display().to_string());
    let found: Vec<Value> = sources
        .available()
        .iter()
        .map(|(tag, source)| {
            let (name, file) = source_of(proofing, tag, source);
            json!({ "language": tag, "source": name, "file": file })
        })
        .collect();
    let loaded: Vec<Value> = sources
        .loaded()
        .iter()
        .map(|(tag, state)| {
            let (name, detail) = state_json(state);
            let source = match state {
                State::Ready(source) => Some(source_of(proofing, tag, source).0),
                _ => None,
            };
            json!({ "language": tag, "state": name, "source": source, "detail": detail })
        })
        .collect();
    Ok(json!({
        "folders": { "person": show(&person), "shipped": show(&shipped) },
        "dictionaries": found,
        "loaded": loaded,
        "memory": sources.memory_estimate(),
        "checked": { "shapes": counts.shapes, "bytes": counts.bytes, "cache_hits": counts.cache_hits },
    }))
}

/// The folder a dictionary is added to, refused in words where there is none. `None` where the dictionaries a person adds last a visit (the browser) and no folder is kept.
fn folder_of(s: &mut Session, cmd: &str) -> Result<Option<PathBuf>> {
    if s.proofing_mut().dictionaries_last_a_visit() {
        return Ok(None);
    }
    let folder = s.proofing_mut().sources().folders().0;
    folder.map(Some).ok_or_else(|| failed(cmd, "this run keeps no settings, so it has no folder for dictionaries"))
}

fn read_path(path: &str, most: usize, cmd: &str) -> Result<Vec<u8>> {
    read_file(Path::new(path), most as u64).map_err(|e| failed(cmd, format!("`{}` could not be read: {e}", crate::error::shown(path))))
}

fn import_error(error: &ImportError, cmd: &str) -> crate::error::EngineError {
    failed(cmd, error.to_string())
}

fn given_of<'a>(p: &'a Value, cmd: &str) -> Result<Given<'a>> {
    let (aff, dic, file) = (optional_text(p, "aff", cmd)?, optional_text(p, "dic", cmd)?, optional_text(p, "file", cmd)?);
    match (aff, dic, file) {
        (Some(aff), Some(dic), None) => Ok(Given::Pair(aff, dic)),
        (None, None, Some(file)) => Ok(Given::Archive(file)),
        _ => Err(bad(cmd, "give `aff` and `dic`, or `file`")),
    }
}

/// The pairs the given files hold.
fn pairs_of(given: &Given<'_>, cmd: &str) -> Result<Vec<Pair>> {
    match *given {
        Given::Pair(aff, dic) => {
            let name = Path::new(dic).file_stem().and_then(std::ffi::OsStr::to_str).ok_or_else(|| bad(cmd, "`dic` must name a file"))?;
            let pair = pair(name, read_path(aff, MAX_DICTIONARY_FILE, cmd)?, read_path(dic, MAX_DICTIONARY_FILE, cmd)?);
            Ok(vec![pair.map_err(|e| import_error(&e, cmd))?])
        }
        Given::Archive(file) => import_archive(&read_path(file, MAX_ARCHIVE_BYTES, cmd)?).map_err(|e| import_error(&e, cmd)),
    }
}

/// The language `p` names, when it names one.
fn language_of(p: &Value, cmd: &str) -> Result<Option<Tag>> {
    let Some(text) = optional_text(p, "language", cmd)? else { return Ok(None) };
    let tag = lang::parse(text.trim()).map_err(|problem| bad(cmd, format!("`language` must be a language tag such as de-DE: {problem}")))?;
    if lang::is_no_language(tag.as_str()) {
        return Err(bad(cmd, "`language` must be a language"));
    }
    Ok(Some(tag))
}

fn add_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "language.add_dictionary";
    refuse_in_group(s, ID)?;
    let given = given_of(p, ID)?;
    let language = language_of(p, ID)?;
    let folder = folder_of(s, ID)?;
    let pairs = pairs_of(&given, ID)?;
    let added = match &folder {
        Some(folder) => {
            let added = install(folder, &pairs, language.as_ref()).map_err(|problem| problem.into_engine(ID))?;
            s.proofing_mut().reread_dictionaries();
            added
        }
        None => s.proofing_mut().add_for_the_visit(&pairs, language.as_ref()).map_err(|problem| problem.into_engine(ID))?,
    };
    let added: Vec<Value> = added.iter().map(|a| json!({ "name": a.name, "language": a.language.as_ref().map(Tag::as_str) })).collect();
    let (place, kept) = match &folder {
        Some(folder) => (json!(folder.display().to_string()), "folder"),
        None => (Value::Null, "visit"),
    };
    Ok(json!({ "added": added, "folder": place, "kept": kept }))
}

fn remove_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "language.remove_dictionary";
    refuse_in_group(s, ID)?;
    required_text(p, "language", ID)?;
    let folder = folder_of(s, ID)?;
    let tag = language_of(p, ID)?.ok_or_else(|| bad(ID, "`language` is needed"))?;
    let removed = match &folder {
        Some(folder) => {
            let removed = remove_pair(folder, &tag).map_err(|problem| problem.into_engine(ID))?;
            if removed > 0 {
                s.proofing_mut().reread_dictionaries();
            }
            removed
        }
        None => s.proofing_mut().remove_from_the_visit(&tag),
    };
    Ok(json!({ "language": tag.as_str(), "removed": removed }))
}
