//! **What a VSDX stencil file says of itself** (`.vssx`, `.vssm`): its title, the `Prompt` of each master and no Quick Shapes (
//! in `docs/commands/file.md`; F1 to F3).
//!
//! A save gives the stencil's writer a copy of the drawing that says them ([`for_file`]), and **the drawing in the session is not changed**: the
//! file's reading is the baseline of the next save, and [`for_session`] gives it back the drawing's title, missing prompts and Quick Shapes. A
//! master's prompt may be made from its alt-text description (`User.visAltDescription` of its one top-level shape), which is only read. A save with
//! no change writes the file as it was, with any Quick Shapes it holds.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_container::xml::xml_char;
use diacraft_doc::{Document, Master, Owner, RawAttrs, Resolver, SheetRef, alt_text};

use crate::Session;
use crate::draw::alt_text::MAX_TEXT_CHARS;
use crate::file::OpenFile;
use crate::stencil::quick;

/// The title a new drawing is given (`Document::new_blank`): a name no person chose.
const NEW_DRAWING_TITLE: &str = "Untitled";

/// The attribute of a `Master` row.
const PROMPT: &str = "Prompt";

/// What the save is, as far as a stencil file is concerned.
pub(super) struct Save<'a> {
    /// Whether the save makes a new file (a first save, a Save As under another name) and not one into the drawing's own file.
    pub new_file: bool,
    /// Whether the save writes the file anew or changes it: not a save into its own file of a drawing with no unsaved change.
    pub rewrites: bool,
    /// The model the drawing's file reads as (the baseline of the next save); `None` for a drawing with no file.
    pub held: Option<&'a Document>,
}

/// The texts of a document's masters: what a prompt is made from.
struct Texts<'a> {
    doc: &'a Document,
    resolver: Resolver<'a>,
    /// The first master of each `ID` (a hostile file may repeat one, and only the first is found by it), and how many masters have it.
    ids: HashMap<u32, (usize, usize)>,
    /// The places of the masters of each [`Mark`], in order.
    marked: HashMap<Mark<'a>, Vec<usize>>,
}

/// What tells a master from the others of its `ID`: its `ID`, `UniqueID`, `BaseID` and names.
type Mark<'a> = (u32, Option<&'a str>, Option<&'a str>, Option<&'a str>, Option<&'a str>);

impl<'a> Texts<'a> {
    fn new(doc: &'a Document) -> Texts<'a> {
        let mut ids: HashMap<u32, (usize, usize)> = HashMap::new();
        let mut marked: HashMap<Mark<'a>, Vec<usize>> = HashMap::new();
        for (at, master) in doc.masters.iter().enumerate() {
            ids.entry(master.id).or_insert((at, 0)).1 += 1;
            marked.entry(mark(master)).or_default().push(at);
        }
        Texts { doc, resolver: Resolver::new(doc), ids, marked }
    }

    /// Whether one master has the `ID`.
    fn alone(&self, id: u32) -> bool {
        self.ids.get(&id).is_some_and(|(_, count)| *count == 1)
    }

    fn is_first(&self, at: usize, id: u32) -> bool {
        self.ids.get(&id).is_some_and(|(first, _)| *first == at)
    }

    /// The master of this document, the drawing's file, that is `master` of the drawing (`alone`: whether the drawing holds one master of its `ID`; `place`: how many masters like it come
    /// before it). With one master of the `ID` on both sides it is that one, with the same `UniqueID` and `BaseID`. Among masters that share an `ID` it is the one of the same [`Mark`] at the
    /// same place: never another master's row.
    fn same_master(&self, master: &Master, alone: bool, place: usize) -> Option<&'a Master> {
        if alone && self.alone(master.id) {
            let found = self.doc.masters.get(self.ids.get(&master.id)?.0)?;
            return (found.unique_id == master.unique_id && found.raw.get("BaseID") == master.raw.get("BaseID")).then_some(&**found);
        }
        let at = *self.marked.get(&mark(master))?.get(place)?;
        self.doc.masters.get(at).map(|found| &**found)
    }

    /// The prompt made for a master: its description, else its name; `None` for one with neither. `first`: whether it is the master its `ID` finds.
    fn made_for(&self, master: &Master, first: bool) -> Option<String> {
        let described = if first { self.description(master) } else { None };
        described.or_else(|| [&master.name, &master.name_u].into_iter().flatten().find(|name| !name.trim().is_empty()).map(|name| writable(name)))
    }

    /// The alt-text description of the master's shape, for a master with one top-level shape that is not deleted.
    fn description(&self, master: &Master) -> Option<String> {
        let mut live = master.shapes.iter().filter(|shape| !shape.del);
        let (Some(only), None) = (live.next(), live.next()) else { return None };
        let at = self.resolver.find_shape(Owner::Master(master.id), only.id)?;
        let found = alt_text::read(&self.resolver, &SheetRef::Shape(at)).description;
        found.has_text().then(|| writable(found.text))
    }
}

/// The copy of `doc` a stencil's writer is given, or `None` when it is given `doc` as it is.
pub(super) fn for_file(doc: &Document, save: &Save<'_>) -> Option<Document> {
    // A save into a file whose reading is not at hand has nothing to compare with, and changes nothing.
    if !save.new_file && save.held.is_none() {
        return None;
    }
    let title = title_for(doc, save);
    let prompts = prompts_for(doc, save);
    // Quick Shapes stay out of the file, unless the save changes nothing and the file holds just these.
    let leaves_out = doc
        .diacraft_child(quick::CHILD)
        .is_some_and(|choice| save.rewrites || save.held.and_then(|held| held.diacraft_child(quick::CHILD)) != Some(choice));
    if title.is_none() && prompts.is_empty() && !leaves_out {
        return None;
    }
    let mut out = doc.clone();
    if let Some(title) = title {
        out.title = title;
    }
    for (at, prompt) in prompts {
        if let Some(slot) = out.masters.get_mut(at) {
            // (The master has no `Prompt`: the one it is given goes after its other attributes.)
            Arc::make_mut(slot).raw.push(PROMPT, &prompt);
        }
    }
    if leaves_out {
        // (A child that is found is one of data this build changes.)
        out.set_diacraft_child(quick::CHILD, None);
    }
    Some(out)
}

/// Restores the drawing's title, missing Prompts and Quick Shapes after reading back a stencil. Other file types use their own reading.
pub(super) fn for_session(mut doc: Document, drawing: Option<&Document>) -> Document {
    let Some(drawing) = drawing else { return doc };
    doc.title = Arc::clone(&drawing.title);
    // The writer emits the master rows in drawing order and the reader keeps that order, even for repeated IDs.
    for (at, original) in drawing.masters.iter().enumerate() {
        let Some(read) = doc.masters.get(at) else { continue };
        if read.id == original.id && original.raw.get(PROMPT).is_none() && read.raw.get(PROMPT).is_some() {
            let attrs = RawAttrs::from_pairs(read.raw.iter().filter(|(name, _)| *name != PROMPT));
            if let Some(slot) = doc.masters.get_mut(at) {
                Arc::make_mut(slot).raw = attrs;
            }
        }
    }
    if let Some(attrs) = quick::held_attrs(drawing) {
        let attrs: Vec<(&str, &str)> = attrs.iter().collect();
        // (Refused only for data of a version this build does not change, which the file holds as the drawing does.)
        doc.set_diacraft_child(quick::CHILD, Some(&attrs));
    }
    doc
}

/// Adopt the stencil reading with the live drawing's metadata. Keep the unmodified reading as the baseline for the next save.
pub(super) fn adopt(s: &mut Session, reading: Document, file: OpenFile, drawing: Option<&Document>) {
    if drawing.is_none() {
        return s.adopt_saved(reading, file);
    }
    s.adopt_saved_with(for_session(reading.clone(), drawing), file, reading);
}

/// The title the file is given, when it is not the drawing's: for a drawing whose title is no name, none in a new file, and its own file's title in a save into it.
fn title_for(doc: &Document, save: &Save<'_>) -> Option<Arc<str>> {
    let given = doc.title.trim();
    if !given.is_empty() && given != NEW_DRAWING_TITLE {
        return None;
    }
    let wanted = if save.new_file { Arc::from("") } else { Arc::clone(&save.held?.title) };
    (wanted != doc.title).then_some(wanted)
}

/// `text` as a file can hold it: at most [`MAX_TEXT_CHARS`] characters, each one XML 1.0 allows (U+FFFD for one it does not).
fn writable(text: &str) -> String {
    text.chars().take(MAX_TEXT_CHARS).map(|c| if xml_char(c) { c } else { '\u{fffd}' }).collect()
}

/// What each master with no `Prompt` is given: `(position, prompt)`.
fn prompts_for(doc: &Document, save: &Save<'_>) -> Vec<(usize, String)> {
    let own = Texts::new(doc);
    let held = save.held.map(Texts::new);
    let mut out = Vec::new();
    // How many masters that nothing tells apart came before each one.
    let mut places: HashMap<Mark<'_>, usize> = HashMap::new();
    for (at, master) in doc.masters.iter().enumerate() {
        let seen = places.entry(mark(master)).or_insert(0);
        let place = *seen;
        *seen += 1;
        if master.raw.get(PROMPT).is_some() {
            continue;
        }
        // The one the drawing's file holds for it; else the master's description or name, in a save that writes them.
        let given =
            held.as_ref().and_then(|texts| texts.same_master(master, own.alone(master.id), place)).and_then(|m| m.raw.get(PROMPT)).map(str::to_owned);
        if let Some(prompt) = given.or_else(|| if save.rewrites { own.made_for(master, own.is_first(at, master.id)) } else { None }) {
            out.push((at, prompt));
        }
    }
    out
}

fn mark(master: &Master) -> Mark<'_> {
    (master.id, master.unique_id.as_deref(), master.raw.get("BaseID"), master.name.as_deref(), master.name_u.as_deref())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/file/stencil_meta/tests.rs"]
mod tests;
