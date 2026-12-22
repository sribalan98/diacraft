//! The spelling check of the text that is open in an editor: the words to mark in one shape's text, as the person types it.
//!
//! An editor asks once a frame. It gives the drawing as it will be once what was typed is sent, so that the languages of the runs are the engine's own and no editor works
//! one out, and it gets the findings in the characters that `shape.set_text` counts. **A window never waits.** A dictionary that is not ready is asked for on a thread of
//! its own and its words are left alone until it is ([`Load::InBackground`]); a test reads it at once ([`Load::Now`]). Of the paragraphs that were not checked before, about `budget` bytes are read a call, and [`EditorCheck::more`] says that
//! the rest is for the next frame. A paragraph longer than [`PIECE_BYTES`] is read as several pieces, cut at white space, so that a repeated word across a cut is not
//! found.

use std::borrow::Cow;
use std::sync::Arc;

use diacraft_doc::lang::{Effective, Tag};
use diacraft_proof::{Finding, Kind, Load, Sources, Span, State, Words, Work, check_paragraph};

use super::Proofing;
use super::shape_text::{Paragraph, ShapeText};

/// The bytes of text not checked before that an editor reads in one call.
pub const LIVE_CHECK_BYTES: usize = 64 * 1024;
/// The most findings an editor is given.
pub(crate) const MAX_EDITOR_FINDINGS: usize = 4_096;
/// The most bytes of one piece of a paragraph.
const PIECE_BYTES: usize = 32 * 1024;
/// The most languages an answer names as loading.
const MAX_LOADING: usize = diacraft_proof::MAX_DOC_LANGUAGES;

/// One word of the editor's text that is wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorFinding {
    /// The characters of the shape's editable text the word covers, `start..end`.
    pub start: usize,
    pub end: usize,
    /// The word.
    pub word: String,
    /// The language it was checked in.
    pub language: Option<Tag>,
    /// Whether it is a word written twice in a row (the second one) and not a word no dictionary knows.
    pub repeated: bool,
}

/// What an editor is told.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EditorCheck {
    /// In the order of the text; no two overlap.
    pub findings: Vec<EditorFinding>,
    /// The languages of the text whose dictionary is on its way: their words are not marked yet.
    pub loading: Vec<Tag>,
    /// The languages of the text with no dictionary to read: their words are not marked.
    pub missing: Vec<Tag>,
    /// Some of the text was not checked in this call: ask again.
    pub more: bool,
}

/// A stretch of a paragraph: its text, the spans of language counted from its start and the character of the paragraph it starts at.
struct Piece<'a> {
    text: &'a str,
    spans: Cow<'a, [Span]>,
    at: usize,
}

impl Proofing {
    /// The findings of an editor's text: what was kept, or a check of each piece of each paragraph until `budget` bytes of text are read.
    pub(crate) fn check_editor(&mut self, text: &ShapeText, budget: usize, load: Load) -> EditorCheck {
        let options = self.check_options();
        self.custom();
        let mut out = EditorCheck::default();
        let Proofing { custom: Some(custom), ignored, sources, cache, counts, custom_generation, ignored_generation, passed, .. } = self else {
            return out;
        };
        let generations = [*custom_generation, *ignored_generation, diacraft_proof::dictionary_generation()];
        let mut left = budget.max(1);
        for paragraph in &text.paragraphs {
            // The characters of the paragraph are read once, and only when something was passed over.
            let chars: Option<Vec<char>> = (!passed.is_empty() && text.place.is_some()).then(|| paragraph.text.chars().collect());
            for piece in pieces(paragraph) {
                if out.findings.len() >= MAX_EDITOR_FINDINGS {
                    return out;
                }
                let spans = ready_spans(&piece.spans, sources, load, &mut out);
                let key = cache.key(piece.text, &spans, &options, generations);
                let found: Arc<[Finding]> = match cache.get(key) {
                    Some(found) => {
                        counts.cache_hits = counts.cache_hits.saturating_add(1);
                        found
                    }
                    None if left == 0 => {
                        out.more = true;
                        continue;
                    }
                    None => {
                        let mut work = Work::default();
                        let words = Words { custom, ignored };
                        let checked = check_paragraph(piece.text, &spans, &options, &words, sources, &mut work);
                        counts.bytes = counts.bytes.saturating_add(work.bytes);
                        left = left.saturating_sub(piece.text.len());
                        let found: Arc<[Finding]> = Arc::from(checked.findings);
                        if checked.unchecked.is_empty() {
                            cache.put(key, Arc::clone(&found), piece.text.len());
                        }
                        found
                    }
                };
                let room = MAX_EDITOR_FINDINGS - out.findings.len();
                let hidden = |finding: &Finding| match (&chars, text.place) {
                    (Some(chars), Some(place)) => {
                        passed.passes(place, chars, piece.at.saturating_add(finding.start), piece.at.saturating_add(finding.end))
                    }
                    _ => false,
                };
                out.findings.extend(found.iter().filter(|finding| !hidden(finding)).take(room).map(|finding| EditorFinding {
                    start: paragraph.editable(piece.at.saturating_add(finding.start)),
                    end: paragraph.editable(piece.at.saturating_add(finding.end)),
                    word: finding.word.clone(),
                    language: finding.language.clone(),
                    repeated: finding.kind == Kind::Repeated,
                }));
            }
        }
        out
    }
}

/// The paragraph as pieces of at most [`PIECE_BYTES`] bytes, cut at white space where there is any.
fn pieces(paragraph: &Paragraph) -> Vec<Piece<'_>> {
    if paragraph.text.len() <= PIECE_BYTES {
        return vec![Piece { text: &paragraph.text, spans: Cow::Borrowed(&paragraph.spans), at: 0 }];
    }
    let mut out = Vec::new();
    let mut rest: &str = &paragraph.text;
    let mut at = 0;
    while !rest.is_empty() {
        let cut = cut_of(rest);
        let (text, next) = rest.split_at(cut);
        let chars = text.chars().count();
        out.push(Piece { text, spans: Cow::Owned(spans_within(&paragraph.spans, at, at.saturating_add(chars))), at });
        at = at.saturating_add(chars);
        rest = next;
    }
    out
}

/// The byte at which to cut `text`: its length when it is short, else after the last white space before [`PIECE_BYTES`] and, where there is none, before the character
/// that would pass it. Never 0 for a text that is not empty.
fn cut_of(text: &str) -> usize {
    if text.len() <= PIECE_BYTES {
        return text.len();
    }
    let mut space = None;
    let mut fits = 0;
    for (at, c) in text.char_indices() {
        let end = at + c.len_utf8();
        if end > PIECE_BYTES {
            break;
        }
        if c.is_whitespace() {
            space = Some(end);
        }
        fits = end;
    }
    space.unwrap_or(fits).max(1)
}

/// The parts of `spans` that lie in `from..to`, counted from `from`.
fn spans_within(spans: &[Span], from: usize, to: usize) -> Vec<Span> {
    spans
        .iter()
        .filter(|span| span.range.end > from && span.range.start < to)
        .map(|span| Span { range: span.range.start.max(from) - from..span.range.end.min(to) - from, language: span.language.clone() })
        .collect()
}

/// Names `tag` once in `held`, up to [`MAX_LOADING`] languages.
fn name_language(held: &mut Vec<Tag>, tag: &Tag) {
    if held.len() < MAX_LOADING && !held.contains(tag) {
        held.push(tag.clone());
    }
}

/// `spans` with the languages that are not ready taken out, so that the check reads nothing it would have to wait for. A language that was never asked for is asked for,
/// and is loading until a later call, unless `load` reads it now.
fn ready_spans(spans: &[Span], sources: &Sources, load: Load, out: &mut EditorCheck) -> Vec<Span> {
    spans
        .iter()
        .map(|span| {
            let Effective::Language(tag) = &span.language else { return span.clone() };
            let known = match load {
                Load::Now => Some(sources.load_now(tag)),
                Load::InBackground => sources.state(tag),
            };
            match known {
                Some(State::Ready(_)) => return span.clone(),
                Some(State::Missing(_) | State::Unreadable(_)) => name_language(&mut out.missing, tag),
                state => {
                    if state.is_none() {
                        sources.request(tag);
                    }
                    name_language(&mut out.loading, tag);
                }
            }
            Span { range: span.range.clone(), language: Effective::None }
        })
        .collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/language/proof/editor/tests.rs"]
mod tests;
