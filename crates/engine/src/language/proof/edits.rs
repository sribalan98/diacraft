//! The edits of the Spelling command: Change, Change All, Delete and Delete All.
//!
//! A position is a range of a shape's editable characters, and the call names the word it expects there: a text that changed under it is refused and nothing is written.
//! Change All and Delete All search the text of the walk's scope (`scope.rs`) for whole words, not the spelling, so a word in capitals that is never a stop is changed too;
//! each replacement takes the case of what it replaces. Both are one pass over the drawing and one write per shape, and are refused whole past their caps: the length of each
//! changed text and of all of them together is counted before any of it is made, and every occurrence shares one of three spellings of the replacement.

mod caps;

pub(crate) use caps::Caps;

use std::sync::Arc;

use diacraft_doc::lang::{Effective, Tag};
use diacraft_doc::{CellAddr, Document, Owner, Resolver, ShapeRef, SheetRef, TextPart};
use diacraft_proof::Offsets;
use diacraft_proof::dicts::word_key;

use super::scope::{Reading, page_order, page_shapes};
use super::shape_text::{self, Paragraph};
use crate::draw::{
    MAX_TEXT_CHARS, Problem, kept_over, master_text, set_text_range, settle_cells_on_pages, shape_mut, shown_parts, shown_parts_with,
    shown_text_view, shows_something, text_edit_refusal, unfit_char,
};

/// Where an edit aims, and the word it expects there.
pub struct Aim<'a> {
    pub page: u32,
    pub id: u32,
    pub start: usize,
    pub end: usize,
    pub word: &'a str,
}

/// What a Change All or a Delete All did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Replaced {
    pub occurrences: usize,
    pub shapes: usize,
    /// Occurrences left as they are on locked layers.
    pub locked: usize,
}

/// A place in a shape's editable text that the person's walk goes on from: its page, shape and character.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Watch {
    pub page: u32,
    pub id: u32,
    /// How many shapes of the same `ID` come before it on the page.
    pub nth: u32,
    pub at: usize,
}

/// The changes of one shape: ascending and apart.
struct Plan {
    at: ShapeRef,
    page: u32,
    changes: Vec<Change>,
}

/// The replacement in each case it can take, made once.
pub(crate) struct Cases {
    given: Arc<str>,
    capital: Arc<str>,
    upper: Arc<str>,
}

/// A word of a paragraph: its bytes and its characters.
struct Word<'a> {
    text: &'a str,
    bytes: std::ops::Range<usize>,
    chars: std::ops::Range<usize>,
}

/// A range of editable characters and the text that takes its place.
pub(crate) type Change = (usize, usize, Arc<str>);

impl Cases {
    pub(crate) fn new(to: &str) -> Cases {
        let mut rest = to.chars();
        let capital: String = rest.next().map(|first| first.to_uppercase().chain(rest).collect()).unwrap_or_default();
        Cases { given: Arc::from(to), capital: Arc::from(capital), upper: Arc::from(to.to_uppercase()) }
    }

    /// The case of `like` given to the replacement: all capitals where `like` is (two cased letters or more, none lower), a first capital where `like`
    /// begins with one, otherwise as given.
    pub(crate) fn of(&self, like: &str) -> &Arc<str> {
        let cased = like.chars().filter(|c| c.is_uppercase() || c.is_lowercase()).count();
        if cased >= 2 && !like.chars().any(char::is_lowercase) {
            &self.upper
        } else if like.chars().next().is_some_and(char::is_uppercase) {
            &self.capital
        } else {
            &self.given
        }
    }
}

/// The editable text of the shape aimed at, refusing a shape that is not there, whose text is locked, or whose characters are not the word.
fn expect(doc: &Document, aim: &Aim<'_>) -> Result<Vec<char>, Problem> {
    let Aim { page, id, start, end, word } = *aim;
    let view = shown_text_view(doc, page, id).ok_or_else(|| Problem::bad(format!("page {page} has no shape {id}")))?;
    if let Some(why) = text_edit_refusal(doc, page, id) {
        return Err(Problem::failed(why));
    }
    let chars: Vec<char> = view.chars.chars().collect();
    if start >= end || chars.get(start..end).is_none_or(|at| !at.iter().copied().eq(word.chars())) {
        return Err(Problem::failed(format!(
            "the text of shape {id} changed under the word: characters {start} to {end} are not `{}`",
            crate::error::shown(word)
        )));
    }
    Ok(chars)
}

/// Replaces the word aimed at with `to`. Whether the text changed.
pub(crate) fn change(doc: &mut Document, aim: &Aim<'_>, to: &str) -> Result<bool, Problem> {
    expect(doc, aim)?;
    if to == aim.word {
        return Ok(false);
    }
    set_text_range(doc, aim.page, aim.id, aim.start, aim.end, to)
}

/// Deletes the repeated word aimed at, with the white space before it. Whether the text changed, and the character it was deleted from.
pub(crate) fn delete(doc: &mut Document, aim: &Aim<'_>) -> Result<(bool, usize), Problem> {
    let chars = expect(doc, aim)?;
    let not_repeated = || Problem::failed(format!("`{}` is not a repeated word there, so it is not deleted", crate::error::shown(aim.word)));
    let before = chars.get(..aim.start).ok_or_else(not_repeated)?;
    let spaces = before.iter().rev().take_while(|c| c.is_whitespace() && **c != '\n').count();
    let from = aim.start - spaces;
    let prefix: String = before.iter().take(from).collect();
    let previous = diacraft_proof::words(&prefix).pop().ok_or_else(not_repeated)?;
    let offsets = Offsets::new(&prefix);
    let (Some(start), Some(end)) = (offsets.char_of_byte(previous.0), offsets.char_of_byte(previous.1)) else { return Err(not_repeated()) };
    // A field between the two words keeps them apart, as the check reads them.
    let view = shown_text_view(doc, aim.page, aim.id).ok_or_else(not_repeated)?;
    let field_between = view.fields.iter().any(|field| field.at > start && field.at <= aim.start);
    if spaces == 0 || end != from || field_between || prefix.get(previous.0..previous.1).is_none_or(|w| word_key(w) != word_key(aim.word)) {
        return Err(not_repeated());
    }
    Ok((set_text_range(doc, aim.page, aim.id, from, aim.end, "")?, from))
}

/// Where the character `at` is once `changes` (ascending and apart) are made: a place inside a change goes to the end of its new text.
fn moved(at: usize, changes: &[Change]) -> usize {
    let mut place = at;
    for (start, end, with) in changes {
        if *start >= at {
            break;
        }
        let gone = (*end).min(at).saturating_sub(*start);
        place = place.saturating_sub(gone).saturating_add(with.chars().count());
    }
    place
}

/// The parts with each of `changes` (characters of the editable text, ascending and apart) replaced, in one pass. The new text joins the run of the first character
/// replaced; markers and fields stay.
pub(crate) fn replace_many(parts: &[TextPart], changes: &[Change]) -> Vec<TextPart> {
    let mut out: Vec<TextPart> = Vec::with_capacity(parts.len());
    let (mut pos, mut next) = (0_usize, 0_usize);
    for part in parts {
        let TextPart::Chars(text) = part else {
            out.push(part.clone());
            continue;
        };
        let end = pos.saturating_add(text.chars().count());
        let mut chars = text.chars();
        let mut kept = String::with_capacity(text.len());
        let mut at = pos;
        while at < end {
            match changes.get(next) {
                Some((start, stop, with)) if *start <= at => {
                    if *start == at {
                        kept.push_str(with);
                    }
                    let until = (*stop).min(end).max(at);
                    for _ in at..until {
                        chars.next();
                    }
                    at = until;
                    if *stop <= end {
                        next += 1;
                    }
                }
                change => {
                    let until = change.map_or(end, |(start, ..)| (*start).min(end));
                    kept.extend(chars.by_ref().take(until - at));
                    at = until;
                }
            }
        }
        // A part with no characters left is taken out; the markers beside it stay.
        if !kept.is_empty() {
            out.push(TextPart::Chars(Arc::from(kept)));
        }
        pos = end;
    }
    out
}

fn words_of(paragraph: &Paragraph) -> Vec<Word<'_>> {
    let offsets = Offsets::new(&paragraph.text);
    diacraft_proof::words(&paragraph.text)
        .into_iter()
        .filter_map(|(from, to)| {
            let (start, end) = (offsets.char_of_byte(from)?, offsets.char_of_byte(to)?);
            Some(Word { text: paragraph.text.get(from..to)?, bytes: from..to, chars: start..end })
        })
        .collect()
}

/// The language of the character `at` of the paragraph.
fn language_of(paragraph: &Paragraph, at: usize) -> Option<&Effective> {
    paragraph.spans.iter().find(|span| span.range.contains(&at)).map(|span| &span.language)
}

/// The words of a paragraph that are `key`, as ranges of the check's characters with what replaces them.
fn matches(paragraph: &Paragraph, key: &str, to: &Cases, language: Option<&Tag>) -> Vec<Change> {
    words_of(paragraph)
        .into_iter()
        .filter(|word| word_key(word.text) == key)
        .filter(|word| {
            language.is_none_or(|wanted| matches!(language_of(paragraph, word.chars.start), Some(Effective::Language(tag)) if tag == wanted))
        })
        .map(|word| (word.chars.start, word.chars.end, Arc::clone(to.of(word.text))))
        .collect()
}

/// The repeats of `key` in a paragraph: each second word with the white space before it.
fn repeats(paragraph: &Paragraph, key: &str) -> Vec<Change> {
    let words = words_of(paragraph);
    let nothing: Arc<str> = Arc::from("");
    words
        .windows(2)
        .filter_map(|pair| match pair {
            [first, second] if word_key(first.text) == key && word_key(second.text) == key => {
                let gap = paragraph.text.get(first.bytes.end..second.bytes.start)?;
                (!gap.is_empty() && gap.chars().all(char::is_whitespace)).then(|| (first.chars.end, second.chars.end, Arc::clone(&nothing)))
            }
            _ => None,
        })
        .collect()
}

/// Plans the changes of every shape of the walk's scope, as `found` finds them in a paragraph, refused whole past `caps`.
fn plan(
    doc: &Document,
    document: &Tag,
    caps: Caps,
    found: &dyn Fn(&Paragraph) -> Vec<Change>,
    watches: &mut [Watch],
) -> Result<(Vec<Plan>, Replaced), Problem> {
    let mut reading = Reading::new(doc);
    let mut plans: Vec<Plan> = Vec::new();
    let mut done = Replaced::default();
    // The bytes read, and the characters the changed texts would have together.
    let (mut scanned, mut written) = (0_u64, 0_u64);
    for page in page_order(doc) {
        for step in page_shapes(doc, page) {
            let Some(standing) = reading.standing(page, &step.at) else { continue };
            if standing.text_locked {
                continue;
            }
            let text = shape_text::read(&reading.res, &step.at, document);
            scanned = scanned.saturating_add(text.bytes);
            if scanned > caps.bytes {
                return Err(too_much(format!("more than {} MiB of text", caps.bytes >> 20)));
            }
            let mut changes: Vec<Change> = Vec::new();
            for paragraph in &text.paragraphs {
                changes.extend(found(paragraph).into_iter().map(|(start, end, with)| (paragraph.editable(start), paragraph.editable(end), with)));
                if done.occurrences.saturating_add(done.locked).saturating_add(changes.len()) > caps.occurrences {
                    return Err(too_much(format!("more than {} occurrences", caps.occurrences)));
                }
            }
            if changes.is_empty() {
                continue;
            }
            if standing.layer_locked {
                done.locked = done.locked.saturating_add(changes.len());
                continue;
            }
            let length = length_after(&reading.res, &step.at, &changes);
            if length > MAX_TEXT_CHARS {
                return Err(Problem::failed(format!("a text would be more than {MAX_TEXT_CHARS} characters, so nothing was changed")));
            }
            written = written.saturating_add(length as u64);
            if written > caps.bytes {
                return Err(too_much(format!("more than {} MiB of text to write", caps.bytes >> 20)));
            }
            done.occurrences = done.occurrences.saturating_add(changes.len());
            done.shapes += 1;
            if done.shapes > caps.shapes {
                return Err(too_much(format!("more than {} shapes", caps.shapes)));
            }
            for watch in watches.iter_mut().filter(|w| w.page == page && w.id == step.id && w.nth == step.nth) {
                watch.at = moved(watch.at, &changes);
            }
            plans.push(Plan { at: step.at, page, changes });
        }
    }
    Ok((plans, done))
}

/// The characters the text of the shape at `at` would have with `changes` made.
fn length_after(res: &Resolver<'_>, at: &ShapeRef, changes: &[Change]) -> usize {
    let now = shown_parts_with(res, at)
        .iter()
        .map(|part| if let TextPart::Chars(text) = part { text.chars().count() } else { 0 })
        .fold(0, usize::saturating_add);
    // Every occurrence shares one of a few texts, so each is counted once.
    let mut counted: Vec<(&Arc<str>, usize)> = Vec::new();
    let (mut out, mut added) = (0_usize, 0_usize);
    for (start, end, with) in changes {
        out = out.saturating_add(end.saturating_sub(*start));
        let chars = match counted.iter().find(|(text, _)| Arc::ptr_eq(text, with)) {
            Some(&(_, chars)) => chars,
            None => {
                let chars = with.chars().count();
                counted.push((with, chars));
                chars
            }
        };
        added = added.saturating_add(chars);
    }
    now.saturating_sub(out).saturating_add(added)
}

fn too_much(what: String) -> Problem {
    Problem::failed(format!("the drawing has {what}, so nothing was changed"))
}

/// Writes the planned changes, each shape once, and recalculates what reads their text.
fn apply(doc: &mut Document, plans: Vec<Plan>) -> Result<(), Problem> {
    if plans.is_empty() {
        return Ok(());
    }
    let was = doc.clone();
    let res = Resolver::new(&was);
    let mut by_page: Vec<(u32, Vec<(SheetRef, CellAddr)>)> = Vec::new();
    for plan in plans {
        let parts = replace_many(&shown_parts(&was, &plan.at), &plan.changes);
        let chars: usize =
            parts.iter().map(|part| if let TextPart::Chars(text) = part { text.chars().count() } else { 0 }).fold(0, usize::saturating_add);
        if chars > MAX_TEXT_CHARS {
            return Err(Problem::failed(format!("a text would be more than {MAX_TEXT_CHARS} characters, so nothing was changed")));
        }
        let ext = was.shape(&plan.at).and_then(|shape| shape.text.as_ref()).map(|text| text.ext.clone()).unwrap_or_default();
        let over_master = master_text(&res, &plan.at).is_some_and(|master| shows_something(&master.parts));
        let Owner::Page(page) = plan.at.owner else { continue };
        let shape = shape_mut(doc, page, &plan.at.path).ok_or_else(|| Problem::failed("a shape went away"))?;
        shape.text = kept_over(parts, ext, || over_master);
        let cell = (SheetRef::Shape(plan.at.clone()), CellAddr::direct("TheText"));
        match by_page.iter_mut().find(|(at, _)| *at == plan.page) {
            Some((_, cells)) => cells.push(cell),
            None => by_page.push((plan.page, vec![cell])),
        }
    }
    settle_cells_on_pages(doc, &was, by_page)
}

/// Whether `text` may be written into a shape.
fn writable(text: &str) -> Result<(), Problem> {
    if text.chars().take(MAX_TEXT_CHARS + 1).count() > MAX_TEXT_CHARS {
        return Err(Problem::bad(format!("the text to put in must be at most {MAX_TEXT_CHARS} characters")));
    }
    if text.chars().any(unfit_char) {
        return Err(Problem::bad("the text to put in must not contain control characters other than line breaks and tabs, nor U+FFFE or U+FFFF"));
    }
    Ok(())
}

/// Changes every whole word that is `word` in any case, in runs of `language` when one is named, to `to`. Each of `watches` follows its character as the text moves.
pub(crate) fn change_all(
    doc: &mut Document,
    document: &Tag,
    word: &str,
    to: &str,
    language: Option<&Tag>,
    watches: &mut [Watch],
) -> Result<Replaced, Problem> {
    writable(to)?;
    let key = word_key(word);
    let cases = Cases::new(to);
    let (plans, done) = plan(doc, document, Caps::default(), &|paragraph| matches(paragraph, &key, &cases, language), watches)?;
    apply(doc, plans)?;
    Ok(done)
}

/// Deletes every repeat of `word`: the second of two that are it, with the white space before it. Each of `watches` follows its character as the text moves.
pub(crate) fn delete_all(doc: &mut Document, document: &Tag, word: &str, watches: &mut [Watch]) -> Result<Replaced, Problem> {
    let key = word_key(word);
    let (plans, done) = plan(doc, document, Caps::default(), &|paragraph| repeats(paragraph, &key), watches)?;
    apply(doc, plans)?;
    Ok(done)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/language/proof/edits/tests.rs"]
mod tests;
