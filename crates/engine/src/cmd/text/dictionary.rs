//! The person's custom dictionaries as commands: list, words, add and remove a word, new, attach, detach, the default, the language and clear.
//!
//! These are settings of the person, not of a drawing: no undo step, nothing written into a document, and the answer names what changed. A change that
//! cannot be saved is made for this run, and the answer says why it is not saved. A change is saved to the person's files, so a batch or other undo group refuses it.

use std::path::Path;

use diacraft_prefs::{ALL_LANGUAGES, canonical_tag};
use serde_json::{Value, json};

use crate::Session;
use crate::cmd::{CommandSpec, always, optional_text, refuse_in_group, required_text};
use crate::error::{Result, bad, failed};
use crate::file::read_file;
use crate::proof::Changed;

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    let mut specs = words();
    specs.extend(lists());
    specs
}

fn words() -> Vec<CommandSpec> {
    vec![
        cmd!(query "dictionary.list", "List Custom Dictionaries", ["Review", "Proofing"], None, "none", always, list_command),
        cmd!(
            query "dictionary.words",
            "Show Dictionary Words",
            ["Review", "Proofing"],
            None,
            "dictionary: text, optional, the name or file of the dictionary (default the default one)",
            always,
            words_command
        ),
        cmd!(
            "dictionary.add_word",
            "Add to Dictionary",
            ["Review", "Proofing"],
            None,
            "word: text, one word of at most 64 characters; dictionary: text, optional, the name or file of the dictionary (default the default one, made as Custom.dic when there is none)",
            always,
            add_word_command
        ),
        cmd!(
            "dictionary.remove_word",
            "Remove from Dictionary",
            ["Review", "Proofing"],
            None,
            "word: text, the word; dictionary: text, optional, the name or file of the dictionary (default the default one)",
            always,
            remove_word_command
        ),
    ]
}

fn lists() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "dictionary.new",
            "New Custom Dictionary",
            ["Review", "Proofing"],
            None,
            "name: text, the dictionary's name; language: text, optional, all or a language tag such as en-US (default all)",
            always,
            new_command
        ),
        cmd!(
            "dictionary.attach",
            "Attach Custom Dictionary",
            ["Review", "Proofing"],
            None,
            "file: text, the path of a word list to copy in, one word a line in UTF-8 or UTF-16; language: text, optional, all or a language tag (default all)",
            always,
            attach_command
        ),
        cmd!(
            "dictionary.detach",
            "Remove Custom Dictionary",
            ["Review", "Proofing"],
            None,
            "dictionary: text, the name or file of the dictionary to take off the list, its file staying",
            always,
            detach_command
        ),
        cmd!(
            "dictionary.set_default",
            "Set Default Dictionary",
            ["Review", "Proofing"],
            None,
            "dictionary: text, the name or file of the dictionary Add writes to",
            always,
            default_command
        ),
        cmd!(
            "dictionary.set_language",
            "Set Dictionary Language",
            ["Review", "Proofing"],
            None,
            "dictionary: text, the name or file of the dictionary; language: text, all or a language tag",
            always,
            language_command
        ),
        cmd!(
            "dictionary.clear",
            "Clear Custom Dictionary",
            ["Review", "Proofing"],
            None,
            "dictionary: text, the name or file of the dictionary whose every word is removed",
            always,
            clear_command
        ),
    ]
}

/// The list of dictionaries as the commands answer it.
fn dictionaries_json(s: &mut Session) -> Value {
    Value::Array(
        s.proofing_mut()
            .dictionaries()
            .into_iter()
            .map(|d| json!({ "name": d.name, "file": d.file, "language": d.language, "default": d.default, "words": d.words }))
            .collect(),
    )
}

/// What a change did, and whether it is saved.
pub(in crate::cmd) fn saved(mut answer: Value, unsaved: Option<String>) -> Value {
    answer["saved"] = json!(unsaved.is_none());
    if let Some(why) = unsaved {
        answer["save_error"] = json!(why);
    }
    answer
}

/// The list after a change to it.
fn changed_list(s: &mut Session, done: Changed) -> Value {
    let answer = json!({ "dictionary": done.dictionary, "changed": done.changed, "dictionaries": dictionaries_json(s) });
    saved(answer, done.unsaved)
}

fn list_command(s: &mut Session, _: &Value) -> Result<Value> {
    Ok(dictionaries_json(s))
}

fn words_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "dictionary.words";
    let which = optional_text(p, "dictionary", ID)?;
    let (name, words, skipped) = s.proofing_mut().words_of(which).map_err(|problem| problem.into_engine(ID))?;
    Ok(json!({ "dictionary": name, "words": words, "skipped": skipped }))
}

fn word_change(s: &mut Session, p: &Value, cmd: &str, add: bool) -> Result<Value> {
    refuse_in_group(s, cmd)?;
    let word = required_text(p, "word", cmd)?;
    let which = optional_text(p, "dictionary", cmd)?;
    let proofing = s.proofing_mut();
    let done = if add { proofing.add_word(which, word) } else { proofing.remove_word(which, word) };
    let done = done.map_err(|problem| problem.into_engine(cmd))?;
    Ok(saved(json!({ "dictionary": done.dictionary, "word": word.trim(), "changed": done.changed }), done.unsaved))
}

fn add_word_command(s: &mut Session, p: &Value) -> Result<Value> {
    word_change(s, p, "dictionary.add_word", true)
}

fn remove_word_command(s: &mut Session, p: &Value) -> Result<Value> {
    word_change(s, p, "dictionary.remove_word", false)
}

/// The language a dictionary serves, `all` when none is given.
fn served(p: &Value, cmd: &str) -> Result<String> {
    match optional_text(p, "language", cmd)? {
        None => Ok(ALL_LANGUAGES.to_owned()),
        Some(text) if text.trim().eq_ignore_ascii_case(ALL_LANGUAGES) => Ok(ALL_LANGUAGES.to_owned()),
        Some(text) => canonical_tag(text.trim()).ok_or_else(|| bad(cmd, "`language` must be all or a language tag such as en-US")),
    }
}

fn new_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "dictionary.new";
    refuse_in_group(s, ID)?;
    let name = required_text(p, "name", ID)?;
    let language = served(p, ID)?;
    let done = s.proofing_mut().add_dictionary(name, &language, Vec::new()).map_err(|problem| problem.into_engine(ID))?;
    Ok(changed_list(s, done))
}

fn attach_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "dictionary.attach";
    refuse_in_group(s, ID)?;
    let path = Path::new(required_text(p, "file", ID)?);
    let language = served(p, ID)?;
    let name = path.file_stem().and_then(std::ffi::OsStr::to_str).ok_or_else(|| bad(ID, "`file` must name a file"))?.to_owned();
    let bytes =
        read_file(path, diacraft_proof::dicts::MAX_DICT_FILE as u64).map_err(|e| failed(ID, format!("the word list could not be read: {e}")))?;
    let done = s.proofing_mut().add_dictionary(&name, &language, bytes).map_err(|problem| problem.into_engine(ID))?;
    Ok(changed_list(s, done))
}

/// The dictionary `p` names under `dictionary`.
fn named<'a>(p: &'a Value, cmd: &str) -> Result<&'a str> {
    required_text(p, "dictionary", cmd)
}

fn detach_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "dictionary.detach";
    refuse_in_group(s, ID)?;
    let which = named(p, ID)?;
    let done = s.proofing_mut().detach(which).map_err(|problem| problem.into_engine(ID))?;
    Ok(changed_list(s, done))
}

fn default_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "dictionary.set_default";
    refuse_in_group(s, ID)?;
    let which = named(p, ID)?;
    let done = s.proofing_mut().set_default(which).map_err(|problem| problem.into_engine(ID))?;
    Ok(changed_list(s, done))
}

fn language_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "dictionary.set_language";
    refuse_in_group(s, ID)?;
    let which = named(p, ID)?;
    required_text(p, "language", ID)?;
    let language = served(p, ID)?;
    let done = s.proofing_mut().set_dictionary_language(which, &language).map_err(|problem| problem.into_engine(ID))?;
    Ok(changed_list(s, done))
}

fn clear_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "dictionary.clear";
    refuse_in_group(s, ID)?;
    let which = named(p, ID)?;
    let done = s.proofing_mut().clear(which).map_err(|problem| problem.into_engine(ID))?;
    Ok(changed_list(s, done))
}
