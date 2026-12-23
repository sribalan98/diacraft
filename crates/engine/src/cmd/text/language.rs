//! The language of a drawing and of its text: `document.language`, `language.editing`, `language.list`, `language.at` and `language.kinds`.
//!
//! The language of the characters of a text, and Do not check spelling, are `text.format`'s `language` and `no_proofing` (`cmd/format.rs`): one command writes the language of a run.

use diacraft_doc::Document;
use diacraft_doc::lang::{self, Effective, Tag};
use diacraft_prefs::MAX_EDITING_LANGUAGES;
use serde_json::{Value, json};

use crate::Session;
use crate::cmd::params::{optional_bool, optional_range, optional_whole, page_for, required_ids};
use crate::cmd::proofing::{found_dictionaries, proofing_of};
use crate::cmd::{CommandSpec, always, has_document, optional_text, required_text};
use crate::error::{Result, bad, failed};
use crate::formatting::{Said, Unchecked, read_language};
use crate::language::{Ask, list_languages, set_document_language};
use crate::undo_label;

/// The most characters of the words `language.list` filters by.
const MAX_FILTER_CHARS: usize = 256;

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "document.language",
            "Set Document Language",
            ["Review", "Language"],
            None,
            "language: text, the drawing's language as a language tag such as en-US or fr-FR, never no language. It is written to DocLangID and to the language of the core properties together, in the tag's canonical case, and no run of text is rewritten",
            has_document,
            document_language
        ),
        cmd!(
            query "language.editing",
            "Editing Languages",
            ["File", "Options", "Language"],
            None,
            "languages: array of text, optional, the person's editing languages as language tags such as en-US, the first the preferred one, replacing the list: at least one and at most 32, none twice and never x-none. Left out, the list is told and not changed. It is the person's setting and not the drawing's, with no undo step, and a program that keeps settings keeps it",
            always,
            editing
        ),
        cmd!(
            query "language.list",
            "List Languages",
            ["Review", "Language"],
            None,
            "filter: text, optional, words that the tag or the English name of a language must hold, in any case, at most 256 characters, none keeps every language; \
             in_document: boolean, optional, true to list only the languages the open drawing holds",
            always,
            list
        ),
        cmd!(
            query "language.at",
            "Show Language",
            ["Review", "Language"],
            None,
            "ids: array of whole numbers, optional, the shapes whose text to read (a group is read through the shapes inside it, and its own words with them when it shows any), none for the drawing's language; \
             page: whole number, optional. The id of the page (default: the first page holding all the shapes); \
             start: whole number, optional, and with end. It reads only the characters from start up to end of the one shape named, counted in characters from 0 and not counting its fields, as text.format counts them. A point (start equal to end) reads the run before it, the one text typed there joins; \
             end: whole number, optional, see start",
            has_document,
            at
        ),
        cmd!(query "language.kinds", "Show Kinds of Text", ["Review", "Language"], None, "none", has_document, kinds),
    ]
}

/// The language of a drawing, as the answers of `document.language` and `language.at` say it.
fn document_json(doc: &Document) -> Value {
    let tag = lang::reading_language(doc);
    json!({ "language": tag.as_str(), "name": lang::english_name(&tag), "core": doc.props.language.as_deref() })
}

/// Makes the drawing's language `language`: `DocLangID` and the core properties' language together, one undo step, and no run rewritten → `{language, name, core}`, which
/// `language.at` gives for the drawing as well.
fn document_language(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "document.language";
    let text = required_text(p, "language", ID)?;
    let tag = lang::parse(text.trim()).map_err(|problem| bad(ID, format!("`language` must be a language tag such as en-US: {problem}")))?;
    if lang::is_no_language(tag.as_str()) {
        return Err(bad(ID, "`language` must be a language: a drawing is not in no language (x-none)"));
    }
    s.edit_if(undo_label::SET_DOCUMENT_LANGUAGE, |doc| {
        let changed = set_document_language(doc, &tag).map_err(|problem| failed(ID, problem.to_string()))?;
        Ok((document_json(doc), changed))
    })
}

/// The person's editing languages, the preferred one first, changed when `languages` is given → `{editing: [{tag, name}], preferred, changed}`.
fn editing(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "language.editing";
    let changed = match p.get("languages") {
        None | Some(Value::Null) => false,
        Some(given) => {
            let tags = editing_tags(given, ID)?;
            s.change_editing_languages(tags)
        }
    };
    let list: Vec<Value> = s.editing_languages().iter().map(|tag| json!({ "tag": tag.as_str(), "name": lang::english_name(tag) })).collect();
    Ok(json!({ "editing": list, "preferred": s.preferred_language().map(Tag::as_str), "changed": changed }))
}

/// The tags `given` names, checked: an array of at least one and at most [`MAX_EDITING_LANGUAGES`] languages, none twice.
fn editing_tags(given: &Value, id: &str) -> Result<Vec<Tag>> {
    let list = given.as_array().ok_or_else(|| bad(id, "`languages` must be an array of language tags such as en-US"))?;
    if list.is_empty() {
        return Err(bad(id, "`languages` must hold at least one language: the first is the preferred one"));
    }
    if list.len() > MAX_EDITING_LANGUAGES {
        return Err(bad(id, format!("`languages` must hold at most {MAX_EDITING_LANGUAGES} languages")));
    }
    let mut tags: Vec<Tag> = Vec::with_capacity(list.len());
    for item in list {
        let text = item.as_str().ok_or_else(|| bad(id, "each of `languages` must be a language tag such as en-US"))?;
        let tag =
            lang::parse(text.trim()).map_err(|problem| bad(id, format!("each of `languages` must be a language tag such as en-US: {problem}")))?;
        if lang::is_no_language(tag.as_str()) {
            return Err(bad(id, "an editing language is a language, not no language (x-none)"));
        }
        if tags.contains(&tag) {
            return Err(bad(id, format!("`languages` names {} twice", tag.as_str())));
        }
        tags.push(tag);
    }
    Ok(tags)
}

/// The languages a person can pick, the person's own first → `{preferred, languages: [{tag, name, editing, in_document, proofing, source}]}`, and `in_document_cut` (true) when the drawing holds more languages than
/// the 64 it lists.
fn list(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "language.list";
    let filter = optional_text(p, "filter", ID)?;
    if filter.is_some_and(|words| words.chars().nth(MAX_FILTER_CHARS).is_some()) {
        return Err(bad(ID, format!("`filter` must be at most {MAX_FILTER_CHARS} characters")));
    }
    let only_document = optional_bool(p, "in_document", ID)?.unwrap_or(false);
    let held = s.held_languages();
    let in_drawing: Vec<Tag> = held.as_ref().map(|held| held.tags.clone()).unwrap_or_default();
    let editing = s.editing_languages().to_vec();
    let entries = list_languages(&Ask { editing: &editing, document: &in_drawing, filter, only_document });
    let found = found_dictionaries(s);
    let languages: Vec<Value> = entries
        .iter()
        .map(|entry| {
            let mut item = json!({ "tag": entry.tag.as_str(), "name": entry.name, "editing": entry.editing, "in_document": entry.in_document });
            // The dictionaries of the person's and the drawing's languages are read; another's is told only when it is known without reading it.
            if let Some((state, source)) = proofing_of(s, &entry.tag, entry.editing || entry.in_document, &found) {
                item["proofing"] = json!(state);
                item["source"] = json!(source);
            }
            item
        })
        .collect();
    let mut out = json!({ "preferred": s.preferred_language().map(Tag::as_str), "languages": languages });
    if held.is_some_and(|held| held.more_tags) {
        out["in_document_cut"] = json!(true);
    }
    Ok(out)
}

/// `language` and `name` of what a run is in: a tag and its English name, or `x-none` and no name for no language.
fn spoken(now: &Effective) -> (Value, Value) {
    match now {
        Effective::Language(tag) => (json!(tag.as_str()), json!(lang::english_name(tag))),
        Effective::None => (json!("x-none"), Value::Null),
    }
}

/// The language at the caret, of the characters selected, of the shapes selected or of the drawing → `{scope, language, name, first, no_proofing, document}`: `scope` is `caret`, `range`,
/// `shapes` or `drawing`; `language` is a tag, `x-none` for no language or `mixed` when the runs read differ; `first` is the language of the first run read (the run at the caret, or the
/// first run of the first shape: what the status bar names); `no_proofing` is whether the shapes are left unchecked, `true`, `false` or `mixed` (null for the drawing); `document` is the
/// drawing's language; and `cut` is there, true, when a very long text was read only as far as the budget goes.
fn at(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "language.at";
    let ids = match p.get("ids") {
        None | Some(Value::Null) => Vec::new(),
        Some(_) => required_ids(p, "ids", ID)?,
    };
    let range = optional_range(p, ID)?;
    let doc = s.document_or(ID)?;
    let named = optional_whole(p, "page", ID)?;
    if let Some(page) = named {
        crate::draw::require_page(doc, page).map_err(|e| e.into_engine(ID))?;
    }
    let document = lang::reading_language(doc);
    let own = json!({ "language": document.as_str(), "name": lang::english_name(&document) });
    if ids.is_empty() {
        if range.is_some() {
            return Err(bad(ID, "`start` and `end` are of the characters of one shape: name it in `ids`"));
        }
        return Ok(
            json!({ "scope": "drawing", "language": own["language"], "name": own["name"], "first": own, "no_proofing": Value::Null, "document": own }),
        );
    }
    let page = page_for(doc, named, &ids, ID)?;
    let read = read_language(doc, page, &ids, range, &document).map_err(|problem| problem.into_engine(ID))?;
    let ((language, name), mixed) = match &read.said {
        Said::One(now) => (spoken(now), false),
        Said::Mixed => ((json!("mixed"), Value::Null), true),
    };
    let (first_language, first_name) = spoken(&read.first);
    let scope = match range {
        Some((start, end)) if start == end => "caret",
        Some(_) => "range",
        None => "shapes",
    };
    let no_proofing = match read.unchecked {
        Unchecked::Every => json!(true),
        Unchecked::Never => json!(false),
        Unchecked::Partly => json!("mixed"),
    };
    let mut out = json!({
        "scope": scope,
        "language": language,
        "name": name,
        "mixed": mixed,
        "first": { "language": first_language, "name": first_name },
        "no_proofing": no_proofing,
        "document": own,
    });
    if read.cut {
        out["cut"] = json!(true);
    }
    Ok(out)
}

/// The kinds of text the open drawing holds → `{asian, complex, rtl}`, and `cut` (true) when a very large drawing was read only as far as the budget goes.
fn kinds(s: &mut Session, _: &Value) -> Result<Value> {
    const ID: &str = "language.kinds";
    let held = s.held_languages().ok_or_else(|| failed(ID, "no document open"))?;
    let mut out = json!({ "asian": held.asian, "complex": held.complex, "rtl": held.rtl });
    if held.cut {
        out["cut"] = json!(true);
    }
    Ok(out)
}
