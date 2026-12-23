//! Search for shapes: the whole words of a query in the names and search words of the masters of every stencil.
//! The rules are
//! in `docs/commands/stencils.md`, "Search for shapes" (to -4).
//!
//! A built-in master's words are its name, those of `super::keywords` or of its family's table, its aliases' names and its stencil's subject words
//! ([`super::subject_words`]); a bundled file's masters have theirs in the stencil index ([`crate::stencil::bundled_rows`]), so no file is read or
//! asked for. The stencils are read in the order, which decides what is read when the budget runs out, and the answer is put in
//! the ([`name_key`]). Each master is charged for its text before it is read, within [`MAX_SEARCHED_MASTERS`] and
//! [`MAX_SEARCHED_BYTES`]; a word of a master is compared with at most [`MAX_QUERY_WORDS`] words of the query, and a master stops being read once it
//! is decided. A match is held as a reference until the answer is in order, and its entry is made only if it is listed.

mod budget;
mod collector;
mod outcome;
mod query;
mod query_problem;
mod source;

pub use budget::MAX_SEARCHED_MASTERS;
pub use collector::MAX_KEYWORD_BYTES;
pub use outcome::Outcome;
pub use query::{MAX_QUERY_WORDS, MAX_WORD_CHARS};

pub(crate) use query::Query;
pub(crate) use query_problem::QueryProblem;

use diacraft_doc::Master;
use diacraft_sort::SharedSort as _;
use serde_json::{Value, json};

use crate::stencil::bundled_rows::{self, Bundled};
use crate::stencil::opened::{MasterEntry, OpenedStencil, OpenedStencils};
use crate::stencil::{MasterSpec, StencilSpec, catalogue, master_json_in, stencils_not_in, subject_words};

pub(in crate::stencil) use collector::cut;

use budget::Budget;
use collector::Collector;
use source::Source;

/// The longest query, in characters.
pub const MAX_QUERY_CHARS: usize = 256;
/// The most bytes of names and search words one search reads, over all the stencils.
pub const MAX_SEARCHED_BYTES: usize = 16 * 1024 * 1024;
/// The most masters an answer lists.
pub const MAX_LISTED: usize = 500;
/// The shapes of a master whose search words are read (its page sheet is read besides): the ones a listing sizes.
const KEYWORD_SHAPES: usize = 8;
/// The shapes of a master that are looked at to find them: the first of them, deleted or not (a master of thousands of deleted shapes costs this much, and no more).
const KEYWORD_SCAN: usize = 64;

/// What a search is charged against, and what stopped it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// [`MAX_SEARCHED_MASTERS`] masters had been looked at.
    Masters,
    /// [`MAX_SEARCHED_BYTES`] bytes had been read.
    Bytes,
}

/// The stencil's masters that matched.
#[derive(Clone, Debug)]
pub struct Group {
    pub id: String,
    pub name: String,
    pub builtin: bool,
    /// Whether the stencil is open in the session (a built-in stencil that a template left closed is searched as well, and a bundled one that is closed).
    pub open: bool,
    /// The masters as `stencil.list` has them.
    pub masters: Vec<Value>,
}

/// What a master matched by, which says when it gets one of the [`MAX_LISTED`] places.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum By {
    /// Its own name, search words and the names an alias keeps for it.
    OwnWords,
    /// Only with the subject words of its stencil counted as well.
    SubjectWords,
}

/// A match as it waits for the answer to be put in order.
struct Held<'a> {
    master: Entry<'a>,
    by: By,
}

/// A master that matched, of one of the two kinds of stencil, kept until the answer is in order. Its entry is made only if it is listed.
enum Entry<'a> {
    Builtin(&'static StencilSpec, &'static MasterSpec),
    File(&'a MasterEntry),
}

impl Entry<'_> {
    pub(crate) fn name(&self) -> &str {
        match self {
            Entry::Builtin(_, m) => m.name,
            Entry::File(entry) => &entry.name,
        }
    }

    /// The master as `stencil.list` has it.
    fn listed(&self) -> Value {
        match self {
            Entry::Builtin(spec, m) => master_json_in(spec, m),
            Entry::File(entry) => entry.to_json(),
        }
    }
}

/// The text of a sheet's `ShapeKeywords` cell: its element text, else its `V`; nothing for a blank one.
fn cell_text(sheet: &diacraft_doc::Sheet) -> Option<&str> {
    let cell = sheet.cell("ShapeKeywords")?;
    cell.text().or_else(|| cell.value.as_ref().map(|v| v.text())).filter(|t| !t.trim().is_empty())
}

/// The search words of a master of a stencil file: the texts of its `ShapeKeywords` cells (the page sheet's first, then those of its first shapes), each cut to
/// [`MAX_KEYWORD_BYTES`] when it is read. Nothing is copied: the texts are the model's own.
pub(in crate::stencil) fn keyword_texts(master: &Master) -> Vec<&str> {
    let mut texts: Vec<&str> = Vec::new();
    texts.extend(cell_text(&master.sheet));
    for shape in master.shapes.iter().take(KEYWORD_SCAN).filter(|s| !s.del).take(KEYWORD_SHAPES) {
        texts.extend(cell_text(&shape.sheet));
    }
    texts
}

/// What the names of stencils and of masters are put in order by: the name in lower case, compared character by character, by code point.
fn name_key(name: &str) -> String {
    name.to_lowercase()
}

/// The stencils a search reads, in order: the built-in ones that are open, the other built-in ones, the bundled ones that are closed, the stencil files.
fn sources(opened: &OpenedStencils) -> Vec<Source<'_>> {
    let open = opened.open_builtins();
    let mut sources: Vec<Source<'_>> = Vec::with_capacity(open.len() + opened.len() + 8);
    sources.extend(open.iter().filter_map(|id| crate::stencil::builtin_stencil(id)).map(|s| Source::Builtin(s, true)));
    sources.extend(stencils_not_in(open).map(|s| Source::Builtin(s, false)));
    sources.extend(bundled_rows::rows().iter().filter(|row| opened.bundled_open(row.id).is_none()).map(Source::Closed));
    sources.extend(opened.iter().map(|s| Source::File(s)));
    sources
}

/// The masters of all the stencils a search reads.
fn total_masters(sources: &[Source<'_>]) -> usize {
    sources
        .iter()
        .map(|s| match s {
            Source::Builtin(spec, _) => spec.listed().len(),
            Source::Closed(row) => row.listed().len(),
            Source::File(stencil) => stencil.master_count(),
        })
        .fold(0_usize, usize::saturating_add)
}

/// Searches every stencil of `opened` (and the built-in ones) for `query`.
pub(crate) fn search(opened: &OpenedStencils, query: &Query) -> Outcome {
    let sources = sources(opened);
    let total = total_masters(&sources);
    let mut c = Collector { matches: 0, searched: 0, tokens: 0, bytes: 0, keywords_cut: 0, budget: Budget::new() };
    // Each stencil that holds a match, with its matches, in the order the stencils are read.
    let mut found: Vec<(&Source<'_>, Vec<Held<'_>>)> = Vec::new();
    for source in &sources {
        let mut held = Vec::new();
        match source {
            Source::Builtin(spec, _) => search_builtin(&mut c, &mut held, spec, query),
            Source::Closed(row) => search_closed(&mut c, &mut held, row, query),
            Source::File(stencil) => search_file(&mut c, &mut held, stencil, query),
        }
        if !held.is_empty() {
            found.push((source, held));
        }
        if c.budget.stop.is_some() {
            break;
        }
    }
    let (groups, listed) = listed_groups(found);
    Outcome {
        groups,
        matches: c.matches,
        listed,
        searched: c.searched,
        total,
        stopped: c.budget.stop,
        tokens: c.tokens,
        bytes: c.bytes,
        keywords_cut: c.keywords_cut,
    }
}

/// The groups of the answer, in order, each with its masters in order, as far as the [`MAX_LISTED`] places go, and how many are listed. A group that gets no place is not listed.
///
/// The places go first to the masters that matched by their own words ([`By::OwnWords`]) and then, as far as places are left, to the ones that needed their stencil's subject
/// words, each kind in the order of the answer: a word that many stencils are about does not push out the shapes named by it. What is listed stands in the answer's order,
/// whichever kind it is.
fn listed_groups(mut found: Vec<(&Source<'_>, Vec<Held<'_>>)>) -> (Vec<Group>, usize) {
    found.shared_sort_by_cached_key(|(source, _)| source.order_key());
    let own = found.iter().flat_map(|(_, held)| held).filter(|m| m.by == By::OwnWords).count();
    let mut own_places = own.min(MAX_LISTED);
    let mut subject_places = MAX_LISTED - own_places;
    let mut groups = Vec::new();
    let mut listed = 0;
    for (source, mut held) in found {
        if own_places == 0 && subject_places == 0 {
            break;
        }
        held.shared_sort_by_cached_key(|m| name_key(m.master.name()));
        let mut masters: Vec<Value> = Vec::new();
        for m in &held {
            let places = match m.by {
                By::OwnWords => &mut own_places,
                By::SubjectWords => &mut subject_places,
            };
            if *places > 0 {
                *places -= 1;
                masters.push(m.master.listed());
            }
        }
        if !masters.is_empty() {
            listed += masters.len();
            groups.push(source.group(masters));
        }
    }
    (groups, listed)
}

/// The masters of a built-in stencil that match.
fn search_builtin<'a>(c: &mut Collector, held: &mut Vec<Held<'a>>, spec: &'static StencilSpec, query: &Query) {
    let catalogue = catalogue::current();
    let subject = subject_words::of(spec.id);
    // A hidden master (a custom line end) is not looked at: the window leaves it out, as it leaves out a stencil file's.
    for m in spec.listed().inspect(|_| crate::stencil::work::examined()).filter(|m| !m.is_hidden()) {
        // Its own search words: those of the catalogue and the names an alias keeps for it; a master with no alias makes no list.
        let words = [catalogue.keywords(m.id)];
        let mut names = catalogue.alias_words(spec.id, m.id).peekable();
        let found = if names.peek().is_none() {
            c.look(query, m.name, &words, subject)
        } else {
            c.look(query, m.name, &words.into_iter().chain(names).collect::<Vec<_>>(), subject)
        };
        match found {
            None => return,
            Some(Some(by)) => c.hold(held, Entry::Builtin(spec, m), by),
            Some(None) => {}
        }
    }
}

/// The masters of a stencil file that match.
fn search_file<'a>(c: &mut Collector, held: &mut Vec<Held<'a>>, stencil: &'a OpenedStencil, query: &Query) {
    // A bundled stencil is one DiaCraft ships: its masters have its subject words. A file a person opened has none.
    let subject = stencil.bundled().map_or("", |row| subject_words::of(row.id));
    for entry in stencil.entries() {
        if !read_entry(c, held, entry, || stencil.keywords(entry), query, subject) {
            return;
        }
    }
}

/// The masters of a bundled stencil that is closed that match, read from the stencil index: they are the file's, and have its stencil's subject words as when it is open.
fn search_closed<'a>(c: &mut Collector, held: &mut Vec<Held<'a>>, row: &'a Bundled, query: &Query) {
    let subject = subject_words::of(row.id);
    for master in row.listed() {
        if !read_entry(c, held, &master.entry, || master.words.clone(), query, subject) {
            return;
        }
    }
}

/// Reads one master of a stencil file, with the search words `keywords` gives (asked for only of a master that is read), and holds it if it matches → whether the budget lets the
/// search go on.
fn read_entry<'a, 'k>(
    c: &mut Collector,
    held: &mut Vec<Held<'a>>,
    entry: &'a MasterEntry,
    keywords: impl FnOnce() -> Vec<&'k str>,
    query: &Query,
    subject: &str,
) -> bool {
    // A hidden master is not looked at (the window leaves it out), and costs a master of the budget and no text.
    if entry.hidden {
        if !c.budget.charge(0) {
            return false;
        }
        c.searched += 1;
        return true;
    }
    match c.look(query, &entry.name, &keywords(), subject) {
        None => false,
        Some(Some(by)) => {
            c.hold(held, Entry::File(entry), by);
            true
        }
        Some(None) => true,
    }
}

/// The answer of `stencil.search`.
pub(crate) fn answer(text: &str, query: &Query, outcome: &Outcome) -> Value {
    let results: Vec<Value> =
        outcome.groups.iter().map(|g| json!({ "id": g.id, "name": g.name, "builtin": g.builtin, "open": g.open, "masters": g.masters })).collect();
    let mut v = json!({
        "text": crate::text::shown(text, MAX_QUERY_CHARS),
        "mode": if query.is_all() { "all" } else { "any" },
        "words": query.words(),
        "matches": outcome.matches,
        "listed": outcome.listed,
        "truncated": outcome.matches > outcome.listed,
        "searched": outcome.searched,
        "total": outcome.total,
        "complete": outcome.stopped.is_none(),
        "results": results,
    });
    let notes = outcome.notes();
    if let (false, Some(map)) = (notes.is_empty(), v.as_object_mut()) {
        map.insert("notes".to_owned(), json!(notes));
    }
    v
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/catalogue/search/tests.rs"]
mod tests;
