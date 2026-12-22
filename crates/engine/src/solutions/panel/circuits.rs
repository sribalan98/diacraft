//! **Circuits and schematic symbols**: a symbol belongs to the breakers, on any
//! page, whose `Circuit` is the same text as its own (trimmed, letter case aside); its label says their spaces and its name, and `User.Spaces` holds
//! the spaces as text.
//!
//! **A person's words are not lost without a word.** The rules write nothing on a symbol with no name and take nothing off it. When a name is
//! cleared, the label goes only while it is still what the rules wrote for the old name, which is worked out from the drawing as the edit found it.
//! When a named symbol's label takes other words off a symbol that was there before the edit, a notice quotes them; a symbol the edit brought (a
//! drop, a paste) is labelled without a notice. **A renamed circuit** renames its symbols, in the edit's undo step, when no breaker keeps the old
//! name; when another breaker keeps it, the symbols stay with it and a notice says so. A symbol that is renamed changes only itself, and no
//! connection is touched.

use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};

use diacraft_doc::{CellAddr, CellEdit, CellWrite, Document, Owner, Resolver, RowKey, SheetRef, TextPart, Value, WriteOrigin};

use super::enclosure::{Part, cut_name};
use super::{Edits, Survey, listed, survey};
use crate::draw::settle::settle_cells;
use crate::draw::{Problem, require_shape, set_text};

/// The spaces and the breakers of one circuit name.
#[derive(Clone, Debug, Default)]
pub(super) struct Circuit {
    /// The space numbers of the breakers of this name that are in a space, the lower first, each once.
    pub spaces: Vec<u32>,
    pub breakers: usize,
}

/// What the rules had written on the symbols as the edit found the drawing.
struct Written {
    circuits: HashMap<String, Circuit>,
    /// The `Circuit` of each symbol that was there, by its page and shape `ID`.
    names: HashMap<(u32, u32), String>,
}

/// What the rules put on one symbol, and the words that this takes off it that a notice is to quote.
struct Label {
    id: u32,
    text: String,
    lost: Option<String>,
}

impl Written {
    fn read(before: &Survey) -> Written {
        let names = before
            .pages
            .iter()
            .flat_map(|page| page.parts.parts.iter().filter(|p| p.word.is_symbol()).map(move |p| ((page.id, p.id), p.circuit.clone())))
            .collect();
        Written { circuits: circuits(before), names }
    }

    /// The label the rules had for symbol `id` of page `page`, empty for one with no name; `None` for a symbol that was not there.
    fn label(&self, page: u32, id: u32) -> Option<String> {
        self.names.get(&(page, id)).map(|name| label(name, self.circuits.get(&key(name))).0)
    }

    /// Whether symbol `id` of page `page` had a name as the edit found it.
    fn was_named(&self, page: u32, id: u32) -> bool {
        self.names.get(&(page, id)).is_some_and(|name| !name.is_empty())
    }
}

/// The circuits of the drawing by their names in lower case.
pub(super) fn circuits(found: &Survey) -> HashMap<String, Circuit> {
    let mut all: HashMap<String, Circuit> = HashMap::new();
    for page in &found.pages {
        for breaker in page.parts.parts.iter().filter(|p| p.word.is_breaker() && !p.circuit.is_empty()) {
            let circuit = all.entry(key(&breaker.circuit)).or_default();
            circuit.breakers = circuit.breakers.saturating_add(1);
            if let Some(at) = page.seats.of.get(&breaker.id) {
                circuit.spaces.extend(at.place.spaces());
            }
        }
    }
    for circuit in all.values_mut() {
        circuit.spaces.sort_unstable();
        circuit.spaces.dedup();
    }
    all
}

/// A name as it is compared: letter case aside.
pub(super) fn key(name: &str) -> String {
    name.to_lowercase()
}

/// The label and the `User.Spaces` text of a symbol named `name`.
fn label(name: &str, circuit: Option<&Circuit>) -> (String, String) {
    if name.is_empty() {
        return (String::new(), String::new());
    }
    let Some(circuit) = circuit else { return ("no breaker with this name".to_owned(), String::new()) };
    let spaces = listed(&circuit.spaces);
    let head = match circuit.spaces.len() {
        0 => "No space".to_owned(),
        1 => format!("Space {spaces}"),
        _ => format!("Spaces {spaces}"),
    };
    let both = if circuit.breakers > 1 { format!(" ({} breakers)", circuit.breakers) } else { String::new() };
    (format!("{head} \u{b7} {name}{both}"), spaces)
}

/// What a shape says of its own, its characters and the results of its fields, and whether it holds a field. Nothing for a shape with no `Text` of its own.
fn own_words(doc: &Document, page: u32, id: u32) -> (String, bool) {
    let text = doc.find_shape(Owner::Page(page), id).and_then(|at| doc.shape(&at)).and_then(|shape| shape.text.as_ref());
    let (mut words, mut field) = (String::new(), false);
    for part in text.iter().flat_map(|t| t.parts.iter()) {
        match part {
            TextPart::Chars(chars) => words.push_str(chars),
            TextPart::Fld { text, .. } => {
                words.push_str(text);
                field = true;
            }
            _ => {}
        }
    }
    (words, field)
}

/// The breakers an edit gave another name, `(old, new)`, one for each old name, in the page's order.
fn renamed(before: &Survey, now: &Survey) -> Vec<(String, String)> {
    let old: HashMap<(u32, u32), &str> = before
        .pages
        .iter()
        .flat_map(|page| page.parts.parts.iter().filter(|p| p.word.is_breaker()).map(move |p| ((page.id, p.id), p.circuit.as_str())))
        .collect();
    let mut seen: HashSet<String> = HashSet::new();
    let mut out = Vec::new();
    for page in &now.pages {
        for part in page.parts.parts.iter().filter(|p| p.word.is_breaker()) {
            let Some(was) = old.get(&(page.id, part.id)) else { continue };
            // A name taken away renames nothing: the symbols keep it, and no breaker has it.
            if !was.is_empty() && !part.circuit.is_empty() && key(was) != key(&part.circuit) && seen.insert(key(was)) {
                out.push(((*was).to_owned(), part.circuit.clone()));
            }
        }
    }
    out
}

/// One cell of a shape of a page, to be written with the text `text`.
fn text_write(doc: &Document, page: u32, id: u32, section: &str, row: &str, text: &str) -> Result<(SheetRef, CellWrite), Problem> {
    let at = require_shape(doc, page, id)?;
    let addr = CellAddr::in_row(section, None, RowKey::name(row), "Value");
    let write = CellWrite { addr, edit: CellEdit::Value(Value::from_text(text)), origin: WriteOrigin::AutomationForce };
    Ok((SheetRef::Shape(at), write))
}

/// Writes the cells of one page and works out what reads them.
fn write_page(doc: &mut Document, page: u32, writes: Vec<(SheetRef, CellWrite)>) -> Result<(), Problem> {
    if writes.is_empty() {
        return Ok(());
    }
    let changed: Vec<(SheetRef, CellAddr)> = writes.iter().map(|(sheet, write)| (sheet.clone(), write.addr.clone())).collect();
    doc.write_batch(writes)?;
    settle_cells(doc, page, changed)
}

/// Gives the symbols of a renamed circuit the new name, unless another breaker keeps the old one. `was` is the survey of the drawing as the edit found it.
fn follow_renames<'a>(doc: &mut Document, was: impl FnOnce() -> &'a Survey, found: &mut Survey, edits: &mut Edits) -> Result<(), Problem> {
    let symbols = found.pages.iter().flat_map(|page| page.parts.parts.iter()).filter(|p| p.word.is_symbol());
    let named: HashSet<String> = symbols.map(|p| key(&p.circuit)).collect();
    // With no symbol there is no one to rename or to speak of, and the drawing as it was is not read.
    if named.is_empty() {
        return Ok(());
    }
    let renames = renamed(was(), found);
    if renames.is_empty() {
        return Ok(());
    }
    let kept = circuits(found);
    let mut changes: HashMap<String, String> = HashMap::new();
    for (old, new) in renames {
        if !named.contains(&key(&old)) {
            continue;
        }
        if kept.contains_key(&key(&old)) {
            edits.notes.push(format!("Another breaker is still named {old}, so its symbols keep that name."));
        } else {
            changes.insert(key(&old), new);
        }
    }
    for page in &mut found.pages {
        let mut writes = Vec::new();
        for part in page.parts.parts.iter_mut().filter(|p| p.word.is_symbol()) {
            let Some(new) = changes.get(&key(&part.circuit)) else { continue };
            if !edits.allow(1) {
                continue;
            }
            writes.push(text_write(doc, page.id, part.id, "Property", "Circuit", new)?);
            part.circuit = cut_name(new);
        }
        write_page(doc, page.id, writes)?;
    }
    Ok(())
}

/// The text `User.Spaces` of a symbol holds now, empty for none.
fn held_spaces(resolver: &Resolver<'_>, part: &Part) -> String {
    let addr = CellAddr::in_row("User", None, RowKey::name("Spaces"), "Value");
    resolver
        .resolve(&SheetRef::Shape(part.at.clone()), &addr)
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()))
        .map_or_else(String::new, |value| value.text().chars().take(1_024).collect())
}

/// Renames and labels the symbols of the drawing (`found` is its survey as the rules of the spaces left it).
pub(super) fn follow(doc: &mut Document, before: &Document, found: &mut Survey, edits: &mut Edits) -> Result<(), Problem> {
    // The drawing as the edit found it is read once, and only when a rule asks.
    let earlier = OnceCell::new();
    let was = || earlier.get_or_init(|| survey(before));
    follow_renames(doc, was, found, edits)?;
    let all = circuits(found);
    let mut written: Option<Written> = None;
    for page in &found.pages {
        let mut writes = Vec::new();
        let mut labels: Vec<Label> = Vec::new();
        {
            let resolver = Resolver::new(doc);
            for part in page.parts.parts.iter().filter(|p| p.word.is_symbol()) {
                if part.circuit.is_empty() {
                    // A symbol with no name is not the rules' to label: its own words and its own `Spaces` are the person's. A name this edit cleared takes the
                    // `Spaces` the rules wrote with it, and nothing of a symbol that had no name.
                    let text = String::new();
                    let (held, field) = own_words(doc, page.id, part.id);
                    if !field && held == text {
                        if held_spaces(&resolver, part) != text {
                            let was_named = written.get_or_insert_with(|| Written::read(was())).was_named(page.id, part.id);
                            if was_named && edits.allow(1) {
                                writes.push(text_write(doc, page.id, part.id, "User", "Spaces", &text)?);
                            }
                        }
                        continue;
                    }
                    let had = written.get_or_insert_with(|| Written::read(was())).label(page.id, part.id);
                    let was_named = had.as_ref().is_some_and(|label| !label.is_empty());
                    if was_named && held_spaces(&resolver, part) != text && edits.allow(1) {
                        writes.push(text_write(doc, page.id, part.id, "User", "Spaces", &text)?);
                    }
                    let rules_words = !field && had.as_ref() == Some(&held);
                    // Only the label of a name that was cleared goes: any other words are the person's.
                    if rules_words && !held.is_empty() {
                        labels.push(Label { id: part.id, text, lost: None });
                    }
                    continue;
                }
                let (text, spaces) = label(&part.circuit, all.get(&key(&part.circuit)));
                if held_spaces(&resolver, part) != spaces && edits.allow(1) {
                    writes.push(text_write(doc, page.id, part.id, "User", "Spaces", &spaces)?);
                }
                let (held, field) = own_words(doc, page.id, part.id);
                if !field && held == text {
                    continue;
                }
                let had = written.get_or_insert_with(|| Written::read(was())).label(page.id, part.id);
                let rules_words = !field && had.as_ref() == Some(&held);
                let lost = (had.is_some() && !rules_words && held != text).then_some(held);
                labels.push(Label { id: part.id, text, lost });
            }
        }
        write_page(doc, page.id, writes)?;
        for Label { id, text, lost } in labels {
            if !edits.allow(1) {
                continue;
            }
            set_text(doc, page.id, id, &text)?;
            let quoted = lost.map_or_else(String::new, |words| cut_name(&words));
            if !quoted.is_empty() {
                edits.notes.push(format!("The words \"{quoted}\" on the symbol were replaced by its circuit."));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/panel/circuits/tests.rs"]
mod tests;
