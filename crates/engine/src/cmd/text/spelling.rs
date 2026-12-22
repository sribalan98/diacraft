//! The spelling check as commands: `spelling.next` and `spelling.check` find, `spelling.check_text` proofs a program's text before it writes it,
//! `spelling.suggest` suggests, and `spelling.change`, `change_all`, `delete`, `delete_all` and `ignore_all` act on what was found.

use diacraft_doc::lang::{self, Effective, Tag};
use diacraft_proof::dicts::check_word;
use diacraft_proof::{Kind, MAX_SUGGESTIONS, MAX_TEXT_CHARS_CHECKED, MENU_SUGGESTIONS, Sources, Span, Unchecked, Why, suggest};
use serde_json::{Value, json};

use crate::Session;
use crate::cmd::params::{listed_ids, optional_range, optional_whole, optional_whole_of, page_for};
use crate::cmd::{CommandSpec, always, has_document, optional_text, required_text, required_u32};
use crate::error::{Result, bad, failed};
use crate::formatting::text_targets;
use crate::proof::{
    Aim, Ask, DEFAULT_WALK_BYTES, Found, MAX_FINDINGS, Place, Position, Replaced, Watch, Within, change, change_all, collect, delete, delete_all,
    from_spans, next,
};
use crate::undo_label;

/// The most stretches of language a program's text is given.
const MAX_SPANS: usize = 256;

/// The positions `resume` and `until` of a Change All or a Delete All, and the places in text that follow them.
struct Places {
    positions: Vec<(&'static str, Position)>,
    watches: Vec<Watch>,
}

impl Places {
    /// The positions where the text now has them, in `answer`.
    fn write(&self, answer: &mut Value) {
        for ((key, position), watch) in self.positions.iter().zip(&self.watches) {
            answer[*key] = position_json(&Position { at: watch.at, ..position.clone() });
        }
    }
}

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    let mut specs = finding();
    specs.extend(acting());
    specs
}

fn finding() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "spelling.next",
            "Find Next Spelling",
            ["Review", "Proofing"],
            None,
            "from: object, optional, where to go on from, as an earlier answer's resume: {page, id, at, nth, page_index, wrapped}. In it page and id are whole \
             numbers and at counts characters of the shape's text, and none starts at the first shape of the first page; until: object, optional. Where the \
             walk ends, as an earlier answer gave it in until, none being from; budget: whole number, optional. Bytes of text read in this call, held from \
             65536 to 16777216 (default 1048576); suggestions: whole number, optional, from 0 to 20, how many suggestions the finding carries (default 5)",
            has_document,
            next_command
        ),
        cmd!(
            query "spelling.check",
            "Check Spelling",
            ["Review", "Proofing"],
            None,
            "ids: array of whole numbers, optional, the shapes to check, a group with its members, none for the whole page or drawing; \
             page: whole number, optional. The id of the one page to check, or of the page holding ids; \
             max: whole number, optional, the most findings, at most 10000 (the default); \
             budget: whole number, optional. Bytes of text read in this call, held from 65536 to 16777216 (default 1048576); \
             from: object, optional, the resume of an earlier answer, to go on from there; \
             suggestions: whole number, optional, from 0 to 20. It is how many suggestions each finding carries (default 5)",
            has_document,
            check_command
        ),
        cmd!(
            query "spelling.check_text",
            "Check Text Spelling",
            ["Review", "Proofing"],
            None,
            "text: text, the text to check, at most 1000000 characters; \
             language: text, optional, the language of all of the text, a tag such as en-US (default the drawing's language); \
             spans: array of objects {start, end, language}, optional. Stretches of characters and their languages, ascending and apart, at most 256, not with language; \
             suggestions: whole number, optional, from 0 to 20, how many suggestions each finding carries (default 5)",
            always,
            check_text_command
        ),
        cmd!(
            query "spelling.suggest",
            "Suggest Spellings",
            ["Review", "Proofing"],
            None,
            "word: text, the word; \
             language: text, optional, its language (default the drawing's language); \
             max: whole number, optional, from 0 to 20, how many suggestions (default 5)",
            always,
            suggest_command
        ),
    ]
}

fn acting() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "spelling.change",
            "Change Spelling",
            ["Review", "Proofing"],
            None,
            "page: whole number, optional. The id of the shape's page (default: the first page holding the shape); id: whole number, the shape; \
             start: whole number. The first character of the word, counted as shape.set_text counts; end: whole number, the character after it; \
             word: text, the word expected there. It is refused when the text changed under it; to: text, what takes its place",
            has_document,
            change_command
        ),
        cmd!(
            "spelling.change_all",
            "Change All Spellings",
            ["Review", "Proofing"],
            None,
            "word: text, the word to change wherever it is a whole word, in any case; to: text, what takes its place, \
             in the case of what it replaces; language: text, optional. Only words in runs of this language; resume: \
             object, optional. A position of spelling.next to go on from, which the answer gives moved to where the \
             text has it after the change; until: object, optional, where the walk ends, moved the same way",
            has_document,
            change_all_command
        ),
        cmd!(
            "spelling.delete",
            "Delete Repeated Word",
            ["Review", "Proofing"],
            None,
            "page: whole number, optional. The id of the shape's page (default: the first page holding the shape); id: whole number, the shape; \
             start: whole number. The first character of the repeated word; end: whole number, the character after it; word: text, the word expected there",
            has_document,
            delete_command
        ),
        cmd!(
            "spelling.delete_all",
            "Delete All Repeated Words",
            ["Review", "Proofing"],
            None,
            "word: text, the word whose every repeat is deleted; resume: object, optional. A position of \
             spelling.next to go on from, which the answer gives moved to where the text has it after the change; \
             until: object, optional, where the walk ends, moved the same way",
            has_document,
            delete_all_command
        ),
        cmd!(
            "spelling.ignore",
            "Ignore",
            ["Review", "Proofing"],
            None,
            "page: whole number, optional. The id of the shape's page (default: the first page holding the shape); id: whole number, the shape; \
             nth: whole number, optional. Which of the shapes of that id on the page, counted from 0 (default 0); \
             start: whole number. The first character of the word, counted as shape.set_text counts; end: whole number, the character after it; \
             word: text, the word expected there, refused when it is no misspelled or repeated word. The check does not stop at that place again, and an open editor does not mark it, \
             until the drawing is closed or another is opened. A change of the word or of the text just round it makes it a finding again. Nothing is saved and it is no undo step",
            has_document,
            ignore_command
        ),
        cmd!(
            "spelling.ignore_all",
            "Ignore All",
            ["Review", "Proofing"],
            None,
            "word: text, the word left alone until another drawing is made or opened",
            has_document,
            ignore_all_command
        ),
        cmd!(query "spelling.ignored", "Show Ignored Words", ["Review", "Proofing"], None, "none", has_document, ignored_command),
    ]
}

/// The count of suggestions `p` asks for: 5 unless it says, at most 20.
fn suggestions_of(p: &Value, key: &str, cmd: &str) -> Result<usize> {
    let asked = optional_whole(p, key, cmd)?.map_or(Ok(MENU_SUGGESTIONS), usize::try_from).map_err(|_| bad(cmd, format!("`{key}` is too large")))?;
    if asked > MAX_SUGGESTIONS {
        return Err(bad(cmd, format!("`{key}` must be at most {MAX_SUGGESTIONS}")));
    }
    Ok(asked)
}

fn position_json(position: &Position) -> Value {
    json!({
        "page": position.page,
        "id": position.id,
        "at": position.at,
        "nth": position.nth,
        "page_index": position.page_index,
        "wrapped": position.wrapped,
    })
}

/// The position `p` gives for `key`, if it gives one.
fn position_of(p: &Value, key: &str, cmd: &str) -> Result<Option<Position>> {
    let value = match p.get(key) {
        None | Some(Value::Null) => return Ok(None),
        Some(Value::Object(map)) => map,
        Some(_) => return Err(bad(cmd, format!("`{key}` must be a position: {{page, id, at}}"))),
    };
    if let Some(other) = value.keys().find(|k| !["page", "id", "at", "nth", "page_index", "wrapped"].contains(&k.as_str())) {
        return Err(bad(cmd, format!("`{key}` takes page, id, at, nth, page_index and wrapped, not `{}`", crate::error::shown(other))));
    }
    let needed = |name: &str| optional_whole_of(value.get(name), name, cmd)?.ok_or_else(|| bad(cmd, format!("`{key}` needs `{name}`")));
    let whole = |name: &str| optional_whole_of(value.get(name), name, cmd).map(|n| n.unwrap_or(0));
    let size = |n: u32| usize::try_from(n).map_err(|_| bad(cmd, format!("`{key}` is too large")));
    let wrapped = match value.get("wrapped") {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(_) => return Err(bad(cmd, format!("`{key}.wrapped` must be true or false"))),
    };
    Ok(Some(Position {
        page: needed("page")?,
        id: needed("id")?,
        at: size(whole("at")?)?,
        nth: whole("nth")?,
        page_index: size(whole("page_index")?)?,
        wrapped,
    }))
}

fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Spelling => "spelling",
        Kind::Repeated => "repeated",
        Kind::Grammar => "grammar",
    }
}

/// The suggestions for a finding: none for a repeated word.
fn suggested(word: &str, language: Option<&Tag>, kind: Kind, max: usize, sources: &Sources) -> Vec<String> {
    match language {
        Some(language) if kind == Kind::Spelling => suggest(word, language, max, sources),
        _ => Vec::new(),
    }
}

fn found_json(found: &Found, max: usize, sources: &Sources) -> Value {
    json!({
        "page": found.page,
        "id": found.id,
        "start": found.start,
        "end": found.end,
        "word": found.word,
        "language": found.language.as_ref().map(Tag::as_str),
        "kind": kind_name(found.kind),
        "nth": found.nth,
        "suggestions": suggested(&found.word, found.language.as_ref(), found.kind, max, sources),
        "locked": found.locked,
    })
}

/// The languages not checked, each with its English name and why.
fn unchecked_json(unchecked: &[Unchecked]) -> Value {
    Value::Array(
        unchecked
            .iter()
            .map(|each| {
                let why = match &each.why {
                    Why::Loading => "its dictionary is loading".to_owned(),
                    Why::Missing(name) => format!("no dictionary (look for {name})"),
                    Why::Unreadable(reason) => format!("its dictionary could not be read: {reason}"),
                    Why::TooManyLanguages => format!("more than {} languages in one drawing", diacraft_proof::MAX_DOC_LANGUAGES),
                };
                json!({ "language": each.language.as_str(), "name": lang::english_name(&each.language), "why": why })
            })
            .collect(),
    )
}

fn next_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "spelling.next";
    let from = position_of(p, "from", ID)?;
    let until = position_of(p, "until", ID)?;
    let budget = optional_whole(p, "budget", ID)?.map_or(DEFAULT_WALK_BYTES, u64::from);
    let max = suggestions_of(p, "suggestions", ID)?;
    s.with_proofing(|doc, document, proofing| {
        // A call with no end starts a new walk, and its notes with it.
        if until.is_none() {
            proofing.start_notes();
        }
        let walked = next(doc, document, proofing, &Ask { from: from.as_ref(), until: until.as_ref(), budget });
        let notes = proofing.notes();
        json!({
            "found": walked.found.as_ref().map(|found| found_json(found, max, proofing.sources())),
            "more": walked.more,
            "done": walked.found.is_none() && !walked.more,
            "resume": walked.resume.as_ref().map(position_json),
            "until": walked.until.as_ref().map(position_json),
            "unchecked": unchecked_json(&notes.unchecked),
            "cut": notes.cut,
        })
    })
    .ok_or_else(|| failed(ID, "no document open"))
}

fn check_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "spelling.check";
    let ids = listed_ids(p, "ids", ID)?;
    let page = optional_whole(p, "page", ID)?;
    let most = optional_whole(p, "max", ID)?.map_or(Ok(MAX_FINDINGS), usize::try_from).map_err(|_| bad(ID, "`max` is too large"))?;
    let budget = optional_whole(p, "budget", ID)?.map_or(DEFAULT_WALK_BYTES, u64::from);
    let from = position_of(p, "from", ID)?;
    let max = suggestions_of(p, "suggestions", ID)?;
    let within = within_of(s, &ids, page, ID)?;
    s.with_proofing(|doc, document, proofing| {
        if from.is_none() {
            proofing.start_notes();
        }
        let collected = collect(doc, document, proofing, &within, from.as_ref(), most, budget);
        let notes = proofing.notes();
        json!({
            "findings": collected.findings.iter().map(|found| found_json(found, max, proofing.sources())).collect::<Vec<_>>(),
            "unchecked": unchecked_json(&notes.unchecked),
            "more": collected.more,
            "resume": collected.resume.as_ref().map(position_json),
            "cut": notes.cut,
        })
    })
    .ok_or_else(|| failed(ID, "no document open"))
}

/// What `ids` and `page` name of the open drawing.
fn within_of(s: &Session, ids: &[u32], page: Option<u32>, cmd: &str) -> Result<Within> {
    let doc = s.document_or(cmd)?;
    if !ids.is_empty() {
        let page = page_for(doc, page, ids, cmd)?;
        let shapes = text_targets(doc, page, ids).map_err(|problem| problem.into_engine(cmd))?;
        return Ok(Within::Shapes(page, shapes.into_iter().collect()));
    }
    match page {
        None => Ok(Within::Drawing),
        Some(page) if doc.page(page).is_some() => Ok(Within::Page(page)),
        Some(page) => Err(bad(cmd, format!("the drawing has no page {page}"))),
    }
}

/// The language a program's text is in when it names none: the drawing's, else the preferred editing language.
fn text_language(s: &Session) -> Tag {
    let preferred = s.preferred_language();
    match s.document() {
        Some(doc) => lang::document_language(doc, preferred),
        None => preferred.cloned().unwrap_or_else(lang::fallback_language),
    }
}

/// The language `text` names: a tag, or `x-none` for no language.
fn effective_of(text: &str, cmd: &str) -> Result<Effective> {
    let tag = lang::parse(text.trim()).map_err(|problem| bad(cmd, format!("`language` must be a language tag such as en-US: {problem}")))?;
    Ok(if lang::is_no_language(tag.as_str()) { Effective::None } else { Effective::Language(tag) })
}

/// The spans a program gives, or its one `language` for all of a text of `chars` characters.
fn spans_of(s: &Session, p: &Value, chars: usize, cmd: &str) -> Result<Vec<Span>> {
    let language = optional_text(p, "language", cmd)?;
    let items = match p.get("spans") {
        None | Some(Value::Null) => {
            let language = match language {
                Some(text) => effective_of(text, cmd)?,
                None => Effective::Language(text_language(s)),
            };
            return Ok(vec![Span { range: 0..chars, language }]);
        }
        Some(Value::Array(items)) if language.is_none() => items,
        Some(Value::Array(_)) => return Err(bad(cmd, "give `language` or `spans`, not both")),
        Some(_) => return Err(bad(cmd, "`spans` must be an array of {start, end, language}")),
    };
    if items.len() > MAX_SPANS {
        return Err(bad(cmd, format!("`spans` holds at most {MAX_SPANS}")));
    }
    let mut spans: Vec<Span> = Vec::with_capacity(items.len());
    for item in items {
        let span = item.as_object().ok_or_else(|| bad(cmd, "each span is {start, end, language}"))?;
        if let Some(other) = span.keys().find(|k| !["start", "end", "language"].contains(&k.as_str())) {
            return Err(bad(cmd, format!("a span takes start, end and language, not `{}`", crate::error::shown(other))));
        }
        let range = optional_range(item, cmd)?.ok_or_else(|| bad(cmd, "a span needs `start` and `end`"))?;
        let language = effective_of(required_text(item, "language", cmd)?, cmd)?;
        if range.0 > range.1 || range.1 > chars || spans.last().is_some_and(|last| range.0 < last.range.end) {
            return Err(bad(cmd, "spans are ascending, apart and within the text"));
        }
        spans.push(Span { range: range.0..range.1, language });
    }
    Ok(spans)
}

fn check_text_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "spelling.check_text";
    let text = required_text(p, "text", ID)?;
    let chars = text.chars().take(MAX_TEXT_CHARS_CHECKED + 1).count();
    if chars > MAX_TEXT_CHARS_CHECKED {
        return Err(bad(ID, format!("`text` must be at most {MAX_TEXT_CHARS_CHECKED} characters")));
    }
    let max = suggestions_of(p, "suggestions", ID)?;
    let spans = spans_of(s, p, chars, ID)?;
    let proofing = s.proofing_mut();
    proofing.start_notes();
    let text = from_spans(text, &spans);
    let findings = proofing.check_shape(&text);
    let notes = proofing.notes();
    Ok(json!({
        "findings": findings
            .iter()
            .map(|f| json!({
                "start": f.start,
                "end": f.end,
                "word": f.word,
                "language": f.language.as_ref().map(Tag::as_str),
                "kind": kind_name(f.kind),
                "suggestions": suggested(&f.word, f.language.as_ref(), f.kind, max, proofing.sources()),
            }))
            .collect::<Vec<_>>(),
        "unchecked": unchecked_json(&notes.unchecked),
        "cut": notes.cut,
    }))
}

fn suggest_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "spelling.suggest";
    let word = check_word(required_text(p, "word", ID)?).map_err(|e| bad(ID, e.to_string()))?.to_owned();
    let max = suggestions_of(p, "max", ID)?;
    let language = match optional_text(p, "language", ID)? {
        Some(text) => match effective_of(text, ID)? {
            Effective::Language(tag) => tag,
            Effective::None => return Err(bad(ID, "`language` must be a language: there are no suggestions in no language")),
        },
        None => text_language(s),
    };
    let proofing = s.proofing_mut();
    let ready = matches!(proofing.dictionary_of(&language), diacraft_proof::State::Ready(_));
    let suggestions = suggest(&word, &language, max, proofing.sources());
    Ok(json!({ "suggestions": suggestions, "language": language.as_str(), "ready": ready }))
}

/// The page, shape, range and word of a change or a delete.
fn aim_of(s: &Session, p: &Value, cmd: &str) -> Result<(u32, u32, usize, usize, String)> {
    let id = required_u32(p, "id", cmd)?;
    let (start, end) = optional_range(p, cmd)?.ok_or_else(|| bad(cmd, "`start` and `end` are needed"))?;
    let word = required_text(p, "word", cmd)?.to_owned();
    let doc = s.document_or(cmd)?;
    let page = page_for(doc, optional_whole(p, "page", cmd)?, &[id], cmd)?;
    Ok((page, id, start, end, word))
}

fn change_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "spelling.change";
    let (page, id, start, end, word) = aim_of(s, p, ID)?;
    let to = required_text(p, "to", ID)?;
    s.edit_if(undo_label::CHANGE_SPELLING, |doc| {
        let changed = change(doc, &Aim { page, id, start, end, word: &word }, to).map_err(|problem| problem.into_engine(ID))?;
        let end = start.saturating_add(to.chars().count());
        Ok((json!({ "changed": changed, "page": page, "id": id, "start": start, "end": end }), changed))
    })
}

fn delete_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "spelling.delete";
    let (page, id, start, end, word) = aim_of(s, p, ID)?;
    s.edit_if(undo_label::DELETE_REPEATED_WORD, |doc| {
        let (changed, from) = delete(doc, &Aim { page, id, start, end, word: &word }).map_err(|problem| problem.into_engine(ID))?;
        Ok((json!({ "changed": changed, "page": page, "id": id, "start": from, "end": from }), changed))
    })
}

/// The one word `p` names under `word`.
fn one_word(p: &Value, cmd: &str) -> Result<String> {
    check_word(required_text(p, "word", cmd)?).map(str::to_owned).map_err(|e| bad(cmd, e.to_string()))
}

/// The language of a drawing's runs with none of their own.
fn drawing_language(s: &Session, cmd: &str) -> Result<Tag> {
    let doc = s.document_or(cmd)?;
    Ok(lang::document_language(doc, s.preferred_language()))
}

fn places_of(p: &Value, cmd: &str) -> Result<Places> {
    let mut positions = Vec::new();
    for key in ["resume", "until"] {
        if let Some(position) = position_of(p, key, cmd)? {
            positions.push((key, position));
        }
    }
    let watches = positions.iter().map(|(_, p)| Watch { page: p.page, id: p.id, nth: p.nth, at: p.at }).collect();
    Ok(Places { positions, watches })
}

/// The answer of a Change All or a Delete All: what changed, and how many words on locked layers were left as they are, in words when there are any.
fn replaced_json(done: Replaced) -> Value {
    let mut answer = json!({ "occurrences": done.occurrences, "shapes": done.shapes, "locked": done.locked });
    if done.locked > 0 {
        let words = if done.locked == 1 { "1 word on a locked layer was".to_owned() } else { format!("{} words on locked layers were", done.locked) };
        answer["says"] = json!(format!("{words} left as {}", if done.locked == 1 { "it is" } else { "they are" }));
    }
    answer
}

fn change_all_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "spelling.change_all";
    let word = one_word(p, ID)?;
    let to = required_text(p, "to", ID)?;
    let language = match optional_text(p, "language", ID)? {
        None => None,
        Some(text) => match effective_of(text, ID)? {
            Effective::Language(tag) => Some(tag),
            Effective::None => return Err(bad(ID, "`language` must be a language")),
        },
    };
    let document = drawing_language(s, ID)?;
    let mut places = places_of(p, ID)?;
    s.edit_if(undo_label::CHANGE_ALL_SPELLING, |doc| {
        let done = change_all(doc, &document, &word, to, language.as_ref(), &mut places.watches).map_err(|problem| problem.into_engine(ID))?;
        let mut answer = replaced_json(done);
        places.write(&mut answer);
        Ok((answer, done.occurrences > 0))
    })
}

fn delete_all_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "spelling.delete_all";
    let word = one_word(p, ID)?;
    let document = drawing_language(s, ID)?;
    let mut places = places_of(p, ID)?;
    s.edit_if(undo_label::DELETE_ALL_REPEATED, |doc| {
        let done = delete_all(doc, &document, &word, &mut places.watches).map_err(|problem| problem.into_engine(ID))?;
        let mut answer = replaced_json(done);
        places.write(&mut answer);
        Ok((answer, done.occurrences > 0))
    })
}

fn ignore_all_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "spelling.ignore_all";
    let word = one_word(p, ID)?;
    let changed = s.proofing_mut().ignore_all(&word).map_err(|problem| problem.into_engine(ID))?;
    Ok(json!({ "ignored": word, "changed": changed }))
}

fn ignored_command(s: &mut Session, _: &Value) -> Result<Value> {
    let proofing = s.proofing_mut();
    Ok(json!({ "words": proofing.ignored(), "places": proofing.passed_places() }))
}

fn ignore_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "spelling.ignore";
    let id = required_u32(p, "id", ID)?;
    let (start, end) = optional_range(p, ID)?.ok_or_else(|| bad(ID, "`start` and `end` are needed"))?;
    let word = required_text(p, "word", ID)?.to_owned();
    let nth = optional_whole(p, "nth", ID)?.unwrap_or(0);
    let doc = s.document_or(ID)?;
    let page = page_for(doc, optional_whole(p, "page", ID)?, &[id], ID)?;
    let changed = s
        .with_proofing(|doc, document, proofing| proofing.pass_over_in(doc, document, Place { page, id, nth }, start, end, &word))
        .ok_or_else(|| failed(ID, "no document open"))?
        .map_err(|problem| problem.into_engine(ID))?;
    Ok(json!({ "page": page, "id": id, "nth": nth, "start": start, "end": end, "word": word, "changed": changed }))
}
