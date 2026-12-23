//! Splitting the runs and paragraphs of a text at the ends of a range, so that formatting reaches the range and nothing else.
//!
//! A shape's text is kept in parts: the characters, the `cp` and `pp` markers that start a run and a paragraph, `tp`
//! markers, and `fld` fields; a marker names a row of `Character` or `Paragraph` by `IX`, and holds until the next of its kind. The run (or the
//! paragraph) that starts before the range or goes on past it is cut at its end, and what is inside gets a row of its own: a copy of the cells the
//! run's row resolves to, past the first with every cell of `diacraft_doc::root_text::row_cells`. (ours;
//! `docs/commands/format.md`, "The whole text or a range") says where a marker goes, what becomes of a row two runs share and of a text with
//! no marker, and how rows are numbered: in text order, or next free, up to [`MAX_NAMED_ROWS`] rows. [`plan`]
//! gives each new marker the next `IX` above every row; the caller (`text.rs`) decides the numbers a file ends up with.

mod kind;

pub(crate) use kind::{Kind, number_rows_in_text_order, rows_named};

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::TextPart;
use diacraft_sort::SharedSort as _;

use crate::draw::Problem;

/// The highest `IX` of a `Character` or `Paragraph` row a marker names: a higher one is treated as absent by a reader.
pub(crate) const MAX_ROW_IX: u32 = 65_535;

/// Most rows a text may name, and most a command writes for one kind of marker in one shape: the numbers from 0 to [`MAX_ROW_IX`], which is all a
/// reader takes and so all a section of a text can hold. A text that names more is refused where it would have to be written.
pub(crate) const MAX_NAMED_ROWS: usize = MAX_ROW_IX as usize + 1;

/// Gives out new `IX`es in order.
pub(crate) struct Alloc {
    next: u32,
}

/// What a split makes of a text.
#[derive(Debug)]
pub(crate) struct Plan {
    /// The parts after the split; `None` when the text is as it was.
    pub parts: Option<Vec<TextPart>>,
    /// Rows to make as copies of rows that resolve already: (the new `IX`, the `IX` it copies).
    pub copies: Vec<(u32, u32)>,
    /// The rows the range's runs use now: the ones to change, in text order, once each.
    pub modify: Vec<u32>,
}

/// The end and start zones of the split, and the rows each copies.
struct SplitSites {
    end_at: usize,
    end_source: u32,
    start_at: usize,
    start_source: u32,
    need_end: bool,
    need_start: bool,
}

/// A run of the text, with where it begins and ends in characters.
struct Run {
    at: usize,
    ix: u32,
    from: usize,
    to: usize,
}

impl Alloc {
    /// An allocator whose first `IX` is `next`.
    pub(crate) fn starting_at(next: u32) -> Alloc {
        Alloc { next }
    }

    fn take(&mut self) -> Result<u32, Problem> {
        if self.next > MAX_ROW_IX {
            return Err(too_many_rows());
        }
        let ix = self.next;
        self.next = self.next.saturating_add(1);
        Ok(ix)
    }
}

/// Whether a run (or a paragraph) that holds the characters `run_from..run_to` is in the range `from..to`: it begins before the range ends and ends
/// after the range begins. A run with no characters (a field's, say) is in the range when it stands strictly inside it; at the range's edge it is not,
/// since a field at the edge of a range is in the run it is in, whatever the range says. A split and the reading of a range both use this.
pub(crate) fn run_in_range(run_from: usize, run_to: usize, from: usize, to: usize) -> bool {
    run_from < to && run_to > from
}

/// The rows of the runs (or paragraphs) of a kind that hold the characters `from..to`, each once, in the order of the text (
/// for `shape.formatting` over a range). **One pass over the parts**, stopping at the first marker at or after `to`; the characters of a part are
/// counted and not looked at. A row that many markers name is listed once (a set beside the list), so a text of a million markers that name two rows
/// gives two. A run with no characters counts only when it holds a field (the field shows text in that run's formatting) and stands strictly inside
/// the range ([`run_in_range`]): an empty run with nothing in it shows nothing, so it does not make the range mixed.
pub(crate) fn rows_in_range(parts: &[TextPart], kind: Kind, from: usize, to: usize) -> Vec<u32> {
    struct Found {
        from: usize,
        to: usize,
        rows: Vec<u32>,
        seen: HashSet<u32>,
    }
    impl Found {
        /// The run in force ended at `end`.
        fn close(&mut self, row: u32, began: usize, end: usize, field: bool) {
            let shows = began < end || field;
            if shows && run_in_range(began, end, self.from, self.to) && self.seen.insert(row) {
                self.rows.push(row);
            }
        }
    }
    let mut found = Found { from, to, rows: Vec::new(), seen: HashSet::new() };
    // The run in force: its row (0 before the first marker), where it began in characters, and whether it holds a field.
    let (mut row, mut began, mut field, mut pos) = (0_u32, 0_usize, false, 0_usize);
    for part in parts {
        crate::tally::core::scanned(kind);
        if let Some(ix) = kind.ix(part) {
            found.close(row, began, pos, field);
            if pos >= to {
                // Every run from here on begins at or after the end of the range.
                return found.rows;
            }
            (row, began, field) = (ix, pos, false);
        } else {
            match part {
                TextPart::Chars(_) => pos = pos.saturating_add(chars_in(part)),
                TextPart::Fld { .. } => field = true,
                _ => {}
            }
        }
    }
    found.close(row, began, pos, field);
    found.rows
}

/// The `Paragraph` row of each paragraph that holds one of the characters `from..to` (counted as `text.format` counts them; a line feed belongs to the
/// paragraph it ends), in text order, at most `most`; an empty range is the paragraph the character `from` is in, or the last one at or past the end.
/// The row in force at the end of a paragraph sets the whole of it: where its line feed stands, and for the last paragraph the row in force
/// at the end of the text. One pass, which stops where the last paragraph asked for ends.
pub(crate) fn paragraph_rows(parts: &[TextPart], from: usize, to: usize, most: usize) -> Vec<u32> {
    let mut rows = Vec::new();
    let (mut in_force, mut read) = (0_u32, 0_usize);
    for part in parts {
        match part {
            TextPart::Pp(ix) => in_force = *ix,
            TextPart::Chars(chars) => {
                for c in chars.chars() {
                    read = read.saturating_add(1);
                    if c == '\n' && read > from {
                        rows.push(in_force);
                        if read >= to || rows.len() >= most {
                            return rows;
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if rows.len() < most {
        rows.push(in_force);
    }
    rows
}

/// The `Character` and `Paragraph` rows that characters typed into a text with none would join: **the last marker of each kind among the markers that
/// open the text** (the characters go after them and ahead of any field), row 0 for a kind with no marker there.
pub(crate) fn rows_when_empty(parts: &[TextPart]) -> (u32, u32) {
    let mut rows = (0, 0);
    for part in parts.iter().take_while(|p| matches!(p, TextPart::Cp(_) | TextPart::Pp(_) | TextPart::Tp(_))) {
        match part {
            TextPart::Cp(ix) => rows.0 = *ix,
            TextPart::Pp(ix) => rows.1 = *ix,
            _ => {}
        }
    }
    rows
}

/// The refusal for a text that needs more rows than a section numbers.
pub(crate) fn too_many_rows() -> Problem {
    Problem::failed(format!("the text has too many runs or paragraphs (rows are numbered up to {MAX_ROW_IX})"))
}

/// How many characters a part holds.
fn chars_in(part: &TextPart) -> usize {
    match part {
        TextPart::Chars(s) => s.chars().count(),
        _ => 0,
    }
}

/// `s` cut after `k` characters.
fn cut(s: &str, k: usize) -> (&str, &str) {
    let at = s.char_indices().nth(k).map_or(s.len(), |(byte, _)| byte);
    s.split_at_checked(at).unwrap_or((s, ""))
}

/// Makes a boundary between parts at `offset` characters (cutting a character part in two when the offset is inside it) and gives the stretch of
/// part indices that stand at the offset: from just after the character part that ends there to the character part that starts there. Characters
/// parts with no characters count as nothing.
fn zone(w: &mut Vec<TextPart>, offset: usize) -> (usize, usize) {
    let (mut pos, mut lo, mut idx) = (0_usize, 0_usize, 0_usize);
    while let Some(part) = w.get(idx) {
        let n = chars_in(part);
        if n == 0 {
            idx += 1;
            continue;
        }
        if pos >= offset {
            return (lo, idx);
        }
        if pos.saturating_add(n) > offset {
            let TextPart::Chars(s) = part else { return (lo, idx) };
            let (head, tail) = cut(s, offset - pos);
            let (head, tail): (Arc<str>, Arc<str>) = (Arc::from(head), Arc::from(tail));
            w.splice(idx..=idx, [TextPart::Chars(head), TextPart::Chars(tail)]);
            return (idx + 1, idx + 1);
        }
        pos = pos.saturating_add(n);
        lo = idx + 1;
        idx += 1;
    }
    (lo, w.len())
}

/// The row named by the last marker of a kind before index `before`.
fn row_in_force(w: &[TextPart], before: usize, kind: Kind) -> u32 {
    w.get(..before).and_then(|head| head.iter().rev().find_map(|p| kind.ix(p))).unwrap_or(0)
}

/// Whether a marker of the kind stands before the first character.
fn starts_with_marker(w: &[TextPart], kind: Kind) -> bool {
    let first = w.iter().position(|p| chars_in(p) > 0);
    match first {
        None => true,
        Some(first) => w.get(..first).is_some_and(|head| head.iter().any(|p| kind.ix(p).is_some())),
    }
}

/// Splits the text so that the characters `from..to` (`from` less than `to`, both within the text) are in runs or paragraphs of their own, and
/// says which rows to make and which to change (`docs/commands/format.md`).
pub(crate) fn plan(parts: &[TextPart], kind: Kind, from: usize, to: usize, alloc: &mut Alloc) -> Result<Plan, Problem> {
    let mut w: Vec<TextPart> = parts.to_vec();
    write_start_marker(&mut w, kind);
    let sites = split_sites(&mut w, kind, from, to);
    let (mut copies, added) = add_split_markers(&mut w, kind, &sites, alloc)?;
    order_copies(&mut copies);
    let runs = runs_of(&w, kind);
    let (modify, repointed) = change_shared_rows(&mut w, kind, &runs, from, to, alloc, &mut copies)?;
    if !(added || repointed) {
        return Ok(Plan { parts: None, copies, modify });
    }
    Ok(Plan { parts: Some(joined(w)), copies, modify })
}

/// The text starts in row 0 whether or not a marker says so; a marker is written out in the copy so that every character has one before it.
fn write_start_marker(w: &mut Vec<TextPart>, kind: Kind) {
    if starts_with_marker(w, kind) {
        return;
    }
    // `pp` goes after the `cp` that opens the text, the order a file writes; `cp` goes first.
    let at = match kind {
        Kind::Run => 0,
        Kind::Paragraph => w.iter().take_while(|p| matches!(p, TextPart::Cp(_))).count(),
    };
    w.insert(at, kind.marker(0));
}

/// The end first: a split there leaves the indices before it where they are. The start's cut may add a part before the end's zone.
fn split_sites(w: &mut Vec<TextPart>, kind: Kind, from: usize, to: usize) -> SplitSites {
    let (lo_e, hi_e) = zone(w, to);
    let parts_before_start = w.len();
    let (lo_s, hi_s) = zone(w, from);
    let shift = w.len().saturating_sub(parts_before_start);
    let (lo_e, hi_e) = (lo_e + shift, hi_e + shift);

    let has_marker = |w: &[TextPart], lo: usize, hi: usize| w.get(lo..hi).is_some_and(|zone| zone.iter().any(|p| kind.ix(p).is_some()));
    let need_end = hi_e < w.len() && !has_marker(w, lo_e, hi_e);
    let need_start = !has_marker(w, lo_s, hi_s);
    let end_source = row_in_force(w, lo_e, kind);
    let start_source = row_in_force(w, lo_s, kind);
    let start_at = match kind {
        Kind::Run => hi_s,
        Kind::Paragraph => lo_s,
    };
    SplitSites { end_at: lo_e, end_source, start_at, start_source, need_end, need_start }
}

/// New rows are numbered in the order of the text, though the later marker goes in first.
fn add_split_markers(w: &mut Vec<TextPart>, kind: Kind, sites: &SplitSites, alloc: &mut Alloc) -> Result<(Vec<(u32, u32)>, bool), Problem> {
    let start_row = if sites.need_start { Some(alloc.take()?) } else { None };
    let end_row = if sites.need_end { Some(alloc.take()?) } else { None };
    let mut copies: Vec<(u32, u32)> = Vec::new();
    let mut changed = false;
    if let Some(row) = end_row {
        w.insert(sites.end_at, kind.marker(row));
        copies.push((row, sites.end_source));
        changed = true;
    }
    if let Some(row) = start_row {
        w.insert(sites.start_at, kind.marker(row));
        copies.push((row, sites.start_source));
        changed = true;
    }
    Ok((copies, changed))
}

/// Copies are listed in the order of the text.
fn order_copies(copies: &mut [(u32, u32)]) {
    copies.shared_sort_by_key(|(new, _)| *new);
}

/// The runs now, with where they begin and end in characters.
fn runs_of(w: &[TextPart], kind: Kind) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    let mut pos = 0_usize;
    for (at, part) in w.iter().enumerate() {
        if let Some(ix) = kind.ix(part) {
            if let Some(last) = runs.last_mut() {
                last.to = pos;
            }
            runs.push(Run { at, ix, from: pos, to: usize::MAX });
        } else {
            pos = pos.saturating_add(chars_in(part));
        }
    }
    if let Some(last) = runs.last_mut() {
        last.to = pos;
    }
    runs
}

/// A row that a run in the range shares with one outside it is not changed for both. Sets and a map stand beside the lists, which keep the
/// order: a range that holds thousands of runs is not walked once for each.
fn change_shared_rows(
    w: &mut [TextPart],
    kind: Kind,
    runs: &[Run],
    from: usize,
    to: usize,
    alloc: &mut Alloc,
    copies: &mut Vec<(u32, u32)>,
) -> Result<(Vec<u32>, bool), Problem> {
    let inside = |r: &Run| run_in_range(r.from, r.to, from, to);
    let outside_rows: HashSet<u32> = runs.iter().filter(|r| !inside(r)).map(|r| r.ix).collect();
    let mut modify: Vec<u32> = Vec::new();
    let mut modify_seen: HashSet<u32> = HashSet::new();
    let mut repointed: HashMap<u32, u32> = HashMap::new();
    let mut changed = false;
    for run in runs.iter().filter(|r| inside(r)) {
        let row = if outside_rows.contains(&run.ix) {
            match repointed.get(&run.ix) {
                Some(new) => *new,
                None => {
                    let new = alloc.take()?;
                    copies.push((new, run.ix));
                    repointed.insert(run.ix, new);
                    new
                }
            }
        } else {
            run.ix
        };
        if row != run.ix
            && let Some(slot) = w.get_mut(run.at)
        {
            *slot = kind.marker(row);
            changed = true;
        }
        if modify_seen.insert(row) {
            modify.push(row);
        }
    }
    Ok((modify, changed))
}

/// The parts with neighbouring character parts made one.
fn joined(w: Vec<TextPart>) -> Vec<TextPart> {
    let mut out: Vec<TextPart> = Vec::with_capacity(w.len());
    for part in w {
        match (out.last_mut(), &part) {
            (Some(TextPart::Chars(before)), TextPart::Chars(after)) => {
                let mut both = String::with_capacity(before.len().saturating_add(after.len()));
                both.push_str(before);
                both.push_str(after);
                *before = Arc::from(both);
            }
            _ => out.push(part),
        }
    }
    out
}

/// The paragraph or paragraphs the characters `from..to` are in, as the characters they run from and to (a paragraph ends with its line break, or
/// with the text); `None` when that holds no characters (a point at the end of a text that ends in a line break).
pub(crate) fn paragraph_bounds(parts: &[TextPart], from: usize, to: usize) -> Option<(usize, usize)> {
    let probe = if to > from { to - 1 } else { from };
    let (mut start, mut end) = (0_usize, None::<usize>);
    let mut pos = 0_usize;
    for part in parts {
        let TextPart::Chars(s) = part else { continue };
        for ch in s.chars() {
            if ch == '\n' {
                if pos < from {
                    start = pos + 1;
                }
                if pos >= probe && end.is_none() {
                    end = Some(pos + 1);
                }
            }
            pos = pos.saturating_add(1);
        }
    }
    let end = end.unwrap_or(pos);
    (start < end).then_some((start, end))
}
