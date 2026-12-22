//! One paragraph checked: craft-proof's answer with DiaCraft's filters over it.
//!
//! The paragraph's text and its spans of language come in characters; the findings go out in characters. A span of no language, of a language with no dictionary ready and
//! the text no span covers are not checked (the languages with no dictionary are named). craft-proof reads the text with the spelling options, grammar off and the text
//! as a fragment; the person's custom words and the drawing's Ignore All list then drop findings.

mod options;
mod words;

pub use options::Options;
pub use words::Words;

use std::collections::HashSet;
use std::ops::Range;

use craft_proof::ProofLang;
use diacraft_doc::lang::{Effective, Tag};

use crate::budget::{MAX_DOC_LANGUAGES, MAX_PIECE_BYTES, MAX_SUGGESTIONS, MAX_TEXT_CHARS_CHECKED, MAX_WORD_CHARS};
use crate::filters::{mask, pieces};
use crate::offsets::Offsets;
use crate::sources::{Sources, Why};

/// What a paragraph's text holds where a field stands: no word goes across it. The shape's text map skips it.
pub const FIELD_SEPARATOR: char = '\u{fffc}';

/// The most languages an answer names as not checked.
const MAX_UNCHECKED: usize = 2 * MAX_DOC_LANGUAGES;

/// A stretch of a paragraph, in characters, and the language it is in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub range: Range<usize>,
    pub language: Effective,
}

/// What is wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A word no dictionary knows.
    Spelling,
    /// A word written twice in a row: the second one.
    Repeated,
    /// A grammar finding, the DiaCraft extra. Grammar is not built, so no check makes one.
    Grammar,
}

/// One thing found, in characters of the paragraph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub start: usize,
    pub end: usize,
    /// The text of the word.
    pub word: String,
    pub language: Option<Tag>,
    pub kind: Kind,
    /// The shape that holds the word refuses a text change. The check says `false`; the caller knows the shape.
    pub locked: bool,
}

/// What a check read: the bytes of text and the words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    pub bytes: u64,
    pub words: u64,
}

/// A language of the paragraph that was not checked, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unchecked {
    pub language: Tag,
    pub why: Why,
}

/// The answer of one check.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Checked {
    /// In the order of the text; no two overlap.
    pub findings: Vec<Finding>,
    pub unchecked: Vec<Unchecked>,
    /// The paragraph was longer than [`MAX_TEXT_CHARS_CHECKED`] characters and the rest was not read.
    pub truncated: bool,
}

/// A stretch of the text in bytes, the language craft-proof checks it in and the run's tag.
pub(crate) struct Run {
    pub(crate) bytes: Range<usize>,
    language: ProofLang,
    pub(crate) tag: Option<Tag>,
}

/// `text` cut to `max` characters, and whether anything was cut.
fn cut_to(text: &str, max: usize) -> (&str, bool) {
    match text.char_indices().nth(max) {
        Some((at, _)) => (text.get(..at).unwrap_or(text), true),
        None => (text, false),
    }
}

/// The languages of a paragraph as runs that cover all of it, in order. A stretch of no language, or of a language that is not ready, is `Other`.
fn runs(spans: &[Span], offsets: &Offsets, sources: &Sources, unchecked: &mut Vec<Unchecked>) -> Vec<Run> {
    let chars = offsets.chars();
    let mut sorted: Vec<&Span> = spans.iter().filter(|s| s.range.start < s.range.end).collect();
    sorted.sort_by_key(|s| s.range.start);
    let other = |from: usize, to: usize| Run { bytes: offsets.byte_of_char(from)..offsets.byte_of_char(to), language: ProofLang::Other, tag: None };
    let mut named: HashSet<Tag> = HashSet::new();
    let mut out: Vec<Run> = Vec::new();
    let mut at = 0;
    for span in sorted {
        let (from, to) = (span.range.start.max(at).min(chars), span.range.end.min(chars));
        if from >= to {
            continue;
        }
        if from > at {
            out.push(other(at, from));
        }
        let mut run = other(from, to);
        if let Effective::Language(tag) = &span.language {
            match sources.ready(tag) {
                Ok(()) => (run.language, run.tag) = (ProofLang::from_tag(Some(tag.as_str())), Some(tag.clone())),
                Err(why) => {
                    if unchecked.len() < MAX_UNCHECKED && named.insert(tag.clone()) {
                        unchecked.push(Unchecked { language: tag.clone(), why });
                    }
                }
            }
        }
        out.push(run);
        at = to;
    }
    if at < chars {
        out.push(other(at, chars));
    }
    out
}

/// The spans craft-proof is given for the piece `piece`: the runs that reach into it, counted from its start.
fn piece_spans(runs: &[Run], piece: &Range<usize>) -> Vec<(Range<usize>, ProofLang)> {
    let first = runs.partition_point(|run| run.bytes.end <= piece.start);
    runs.iter()
        .skip(first)
        .take_while(|run| run.bytes.start < piece.end)
        .map(|run| (run.bytes.start.max(piece.start) - piece.start..run.bytes.end.min(piece.end) - piece.start, run.language))
        .collect()
}

/// The tag of the run that holds byte `at`.
fn tag_at(runs: &[Run], at: usize) -> Option<&Tag> {
    let i = runs.partition_point(|run| run.bytes.end <= at);
    runs.get(i).filter(|run| run.bytes.start <= at).and_then(|run| run.tag.as_ref())
}

/// Checks one paragraph in the languages its spans give, with the person's words. `spans` count characters; the text no span covers is not checked. The languages that
/// are not ready are asked for as `sources` says and named in the answer.
pub fn check_paragraph(text: &str, spans: &[Span], options: &Options, words: &Words<'_>, sources: &Sources, work: &mut Work) -> Checked {
    let (text, truncated) = cut_to(text, MAX_TEXT_CHARS_CHECKED);
    let mut checked = Checked { truncated, ..Checked::default() };
    let offsets = Offsets::new(text);
    let runs = runs(spans, &offsets, sources, &mut checked.unchecked);
    let read = mask(text, &runs);
    let engine = options.for_engine();
    for piece in pieces(&read, MAX_PIECE_BYTES) {
        let Some(part) = read.get(piece.clone()) else { continue };
        work.bytes = work.bytes.saturating_add(part.len() as u64);
        work.words = work.words.saturating_add(craft_proof::words(part).len() as u64);
        for issue in craft_proof::check_text_with(part, &piece_spans(&runs, &piece), &engine, false, true) {
            let (from, to) = (piece.start + issue.start, piece.start + issue.end);
            let (Some(start), Some(end), Some(word)) = (offsets.char_of_byte(from), offsets.char_of_byte(to), text.get(from..to)) else { continue };
            let kind = match issue.kind {
                craft_proof::IssueKind::Spelling => Kind::Spelling,
                craft_proof::IssueKind::Repeated => Kind::Repeated,
                craft_proof::IssueKind::Grammar => Kind::Grammar,
            };
            let language = tag_at(&runs, from);
            if kind == Kind::Spelling && words.take(word, language, options) {
                continue;
            }
            checked.findings.push(Finding { start, end, word: word.to_owned(), language: language.cloned(), kind, locked: false });
        }
    }
    one_finding_a_word(&mut checked.findings);
    checked
}

/// Keeps one finding where two start at one character: a repeated word that is also misspelled is a repeated word, which is deleted or left.
fn one_finding_a_word(findings: &mut Vec<Finding>) {
    findings.sort_by_key(|f| (f.start, f.kind != Kind::Repeated));
    findings.dedup_by_key(|f| f.start);
}

/// The suggestions for `word` in `language`, best first: at most `max`, and never more than [`MAX_SUGGESTIONS`]. None for a word over 64 characters and for a language that
/// is not ready. Suggestions come from the main dictionaries, never from the person's words.
pub fn suggest(word: &str, language: &Tag, max: usize, sources: &Sources) -> Vec<String> {
    let max = max.min(MAX_SUGGESTIONS);
    if max == 0 || word.chars().count() > MAX_WORD_CHARS || sources.ready(language).is_err() {
        return Vec::new();
    }
    let mut found = craft_proof::suggest_in(word, max, ProofLang::from_tag(Some(language.as_str())));
    found.truncate(max);
    found
}
